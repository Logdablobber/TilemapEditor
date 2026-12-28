use std::sync::Arc;

use iced::Task;

use crate::{
    Editor, Message, log,
    tilesets::tileset::TilesetData,
    updating::dialog::DialogsEvent::{
        CloseDialogs, OpenLayerDialog, OpenObjectDialog, OpenSaveDialog, OpenSettingsDialog,
        OpenTilesetDialog, UpdateDialog,
    },
    utils::id::ID,
    widgets::{
        dialogs::{
            layer_dialog::LayerDialog, object_dialog::ObjectDialog, save_dialog::SaveDialog,
            settings_dialog::SettingsDialog, tileset_dialog::TilesetDialog,
        },
        property_editor::property::PropertyData,
    },
};

#[derive(Debug, Clone)]
pub enum DialogsEvent {
    OpenTilesetDialog,
    OpenLayerDialog,
    OpenSettingsDialog,
    OpenObjectDialog,
    OpenSaveDialog,
    CloseDialogs,

    UpdateDialog(Arc<dyn DialogEvent>),
}

pub trait DialogEvent: std::any::Any + std::fmt::Debug + Send + Sync {}

// TODO: Make this TilesetDialog specific
#[derive(Debug, Clone)]
pub enum TypedDialogEvent<T>
where
    T: std::any::Any + std::fmt::Debug + Send + Sync,
{
    NewItem,
    AddItem(T),

    SelectItem(usize),

    Save,
    Saved(Vec<usize>),

    UpdateProperty(ID, PropertyData),
    ToggleOpened(ID, String),
}

impl<T: std::any::Any + std::fmt::Debug + Send + Sync> DialogEvent for TypedDialogEvent<T> {}

pub type TilesetDialogEvent = TypedDialogEvent<TilesetData>;

impl Editor {
    pub fn update_dialog(&mut self, event: DialogsEvent) -> Task<Message> {
        match event {
            OpenTilesetDialog => {
                log!("Opening Tileset Dialog!");
                let world = self.world.borrow();

                let tilesets = world.tilesets.get_tileset_data();

                drop(world);

                self.current_dialog = Some(Box::new(TilesetDialog {
                    selected_index: 0,
                    tilesets: tilesets,
                    world: self.world.clone(),
                }));
            }
            OpenLayerDialog => {
                log!("Openning Layer Dialog!");
                let world = self.world.borrow();
                let layer_defs = world.layer_definitions.borrow();

                let layers = layer_defs.get_layers().clone();
                drop(layer_defs);
                drop(world);

                self.current_dialog = Some(Box::new(LayerDialog {
                    selected_index: 0,
                    layers: layers,
                    world: self.world.clone(),
                    selected_layer_def: None,
                }));
            }
            OpenSettingsDialog => {
                log!("Opening Settings Dialog!");
                self.current_dialog = Some(Box::new(SettingsDialog {
                    world: self.world.clone(),
                }))
            }
            OpenObjectDialog => {
                log!("Opening Object Dialog!");
                let world = self.world.borrow();
                let object_defs = world.obj_templates.borrow();

                let objects = object_defs.get_objs().into_iter().cloned().collect();
                drop(object_defs);
                drop(world);

                self.current_dialog = Some(Box::new(ObjectDialog {
                    selected_index: 0,
                    objects: objects,
                    world: self.world.clone(),
                }))
            }
            OpenSaveDialog => {
                log!("Opening Save Dialog!");
                self.current_dialog = Some(Box::new(SaveDialog {}))
            }
            CloseDialogs => {
                self.current_dialog = None;
            }

            UpdateDialog(event) => {
                if let Some(current_dialog) = &mut self.current_dialog {
                    return current_dialog.update(event.as_ref());
                }
            }
        }

        Task::none()
    }
}
