use std::{ cell::{LazyCell, RefCell}, rc::Rc, sync::{ Arc, LazyLock } };

use iced::{
    Length,
    Renderer,
    Task,
    advanced::widget::operate,
    alignment::Horizontal,
    widget::{ Id, Space, column, container, row, svg },
};

use crate::{
    ASSETS,
    Message,
    log,
    theme::Theme,
    tilemap::{
        layer_definition::{
            LayerDefinition,
            LayerType,
            ObjectLayerDefinition,
            TileLayerDefinition,
        },
        tilemap_world::TilemapWorld,
    },
    updating::{ dialog::{ DialogEvent, DialogsEvent }, state::StateEvent },
    utils::{ globals, id::{ self, ID } },
    widgets::{
        dialog_panel::Dialog,
        operations::list_operations,
        primitives::{
            custom_container::{ custom_container, inset_content_container },
            custom_pick_list::custom_pick_list,
            custom_scrollable::custom_scrollable,
            default_button::default_button,
            reorderable_list::ReorderableList,
        },
        property_editor::{ property::{ HasProperties as _, PropertyData }, property_editor },
    },
};

static LAYER_DEFS: LazyLock<Vec<LayerDefinition>> = LazyLock::new(||
    vec![
        LayerDefinition::new(
            "Tile Layer".into(),
            ID::new(),
            LayerType::TileLayer(
                TileLayerDefinition::new(globals::DEFAULT_TILE_WIDTH, globals::DEFAULT_TILE_WIDTH)
            ),
            vec![]
        ),
        LayerDefinition::new(
            "Object Layer".into(),
            ID::new(),
            LayerType::ObjectLayer(ObjectLayerDefinition::new()),
            vec![]
        )
    ]
);

#[derive(Debug, Clone)]
pub enum LayerDialogEvent {
    AddItem(LayerDefinition),

    SelectItem(usize),

    SelectLayerDef(LayerDefinition),

    Save,
    Saved(Vec<usize>),

    UpdateProperty(ID, PropertyData),
    ToggleOpened(ID, String),
}

impl DialogEvent for LayerDialogEvent {}

pub struct LayerDialog {
    pub selected_index: usize,
    pub layers: Vec<LayerDefinition>,
    pub selected_layer_def: Option<LayerDefinition>,
    pub world: Rc<RefCell<TilemapWorld>>,
}

impl Dialog for LayerDialog {
    fn title(&self) -> &'static str {
        "Layers"
    }

    fn view<'a>(&'a self, theme: &Theme) -> iced::Element<'a, Message, Theme, Renderer> {
        let selected_layer = self.layers.get(self.selected_index);

        let item_height = globals::PIXEL_SIZE * 24.0;

        container(
            column![
                row([
                    custom_container(
                        custom_scrollable(
                            ReorderableList::new(&self.layers, 30.0, item_height, Id::new("layers"))
                                .selected_index(self.selected_index)
                                .on_selected(|index|
                                    Message::Dialog(
                                        DialogsEvent::UpdateDialog(
                                            Arc::new(LayerDialogEvent::SelectItem(index))
                                        )
                                    )
                                ),
                            theme
                        ).y_step_size(item_height)
                    )
                        .style(inset_content_container)
                        .width(Length::FillPortion(1))
                        .height(Length::Fill)
                        .clip(true)
                        .padding(globals::PIXEL_SIZE * 2.0)
                        .into(),
                    Space::new().width(5.0).into(),
                    container(
                        property_editor::view(
                            selected_layer.map(|l| l.get_properties(None)),
                            theme
                        )
                    )
                        .width(Length::FillPortion(1))
                        .height(Length::Fill)
                        .into(),
                ]),
                row![
                    container(
                        row([
                            custom_pick_list(LazyLock::force(&LAYER_DEFS).as_slice(), self.selected_layer_def.clone(), |layer| {
                                Message::Dialog(
                                    DialogsEvent::UpdateDialog(
                                        Arc::new(LayerDialogEvent::SelectLayerDef(layer))
                                    )
                                )
                            })
                                .width(Length::Fixed(globals::PIXEL_SIZE * 128.0))
                                .into(),
                            default_button(
                                svg(ASSETS.svgs["add"].clone()).width(
                                    Length::Fixed(globals::PIXEL_SIZE * 16.0)
                                )
                            )
                                .on_press_maybe(
                                    self.selected_layer_def
                                        .as_ref()
                                        .map(|layer| {
                                            Message::Dialog(
                                                DialogsEvent::UpdateDialog(
                                                    Arc::new(
                                                        LayerDialogEvent::AddItem(layer.clone())
                                                    )
                                                )
                                            )
                                        })
                                )
                                .into(),
                        ])
                    )
                        .align_x(Horizontal::Left)
                        .width(Length::FillPortion(1)),
                    container(
                        default_button(
                            svg(ASSETS.svgs["check"].clone()).width(Length::Fixed(30.0))
                        ).on_press(
                            Message::Dialog(
                                DialogsEvent::UpdateDialog(Arc::new(LayerDialogEvent::Save))
                            )
                        )
                    )
                        .width(Length::FillPortion(1))
                        .align_x(Horizontal::Right)
                ]
            ].align_x(Horizontal::Center)
        )
            .width(Length::Fixed(600.0))
            .height(Length::Fixed(400.0))
            .into()
    }

    fn update(&mut self, event: &dyn std::any::Any) -> Task<Message> {
        let dialog_event_maybe = event.downcast_ref::<LayerDialogEvent>();

        if let Some(dialog_event) = dialog_event_maybe {
            match dialog_event {
                LayerDialogEvent::AddItem(item) => {
                    let mut new_item = item.clone();
                    new_item.id.init();
                    self.layers.push(new_item);

                    return Task::map(
                        operate(list_operations::add_list_item(Id::new("layers"))),
                        |_| Message::None
                    );
                }
                LayerDialogEvent::SelectItem(index) => {
                    self.selected_index = *index;
                }
                LayerDialogEvent::SelectLayerDef(layer_def) => {
                    self.selected_layer_def = Some(layer_def.clone());
                }
                LayerDialogEvent::Save => {
                    log!("Updating Layers!");

                    let operation = list_operations::get_list_order(Id::new("layers"));

                    return Task::map(operate(operation), |order| {
                        Message::Dialog(
                            DialogsEvent::UpdateDialog(Arc::new(LayerDialogEvent::Saved(order)))
                        )
                    });
                }
                LayerDialogEvent::Saved(order) => {
                    let mut world = self.world.borrow_mut();
                    let mut layer_defs = world.layer_definitions.borrow_mut();

                    layer_defs.set_layers(self.layers.clone());

                    layer_defs.reorder_layers(order);

                    drop(layer_defs);
                    world.update_layers();

                    let tasks = world.init();

                    return tasks
                        .chain(Task::done(Message::Dialog(DialogsEvent::CloseDialogs)))
                        .chain(Task::done(Message::State(StateEvent::SaveState)));
                }
                LayerDialogEvent::UpdateProperty(id, property) => {
                    for layer in &mut self.layers {
                        if layer.id == *id {
                            layer.update_property(property);
                            break;
                        }
                    }
                }
                LayerDialogEvent::ToggleOpened(id, group) => {
                    for layer in &mut self.layers {
                        if layer.id == *id {
                            layer.toggle_group_open(group.clone());
                            break;
                        }
                    }
                }
            }
        }

        Task::none()
    }
}
