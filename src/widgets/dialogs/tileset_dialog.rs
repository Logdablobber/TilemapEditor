use std::{ cell::RefCell, rc::Rc, sync::Arc };

use iced::{
    Length,
    Renderer,
    Task,
    advanced::widget::operate,
    alignment::Horizontal,
    widget::{ Id, Space, column, container, row, svg },
};

use crate::{
    ASSETS, Message, load_tileset, log, theme::Theme, tilemap::tilemap_world::TilemapWorld, tilesets::tileset::TilesetData, updating::{
        dialog::{ DialogsEvent, TilesetDialogEvent },
        state::StateEvent,
        tileset::TilesetEvent,
    }, utils::globals, widgets::{
        dialog_panel::Dialog,
        operations::list_operations,
        primitives::{
            custom_container::inset_content_container,
            custom_scrollable::custom_scrollable,
            default_button::default_button,
            reorderable_list::ReorderableList,
        },
        property_editor::{ property::HasProperties as _, property_editor },
    },
};

pub struct TilesetDialog {
    pub selected_index: usize,
    pub tilesets: Vec<TilesetData>,
    pub world: Rc<RefCell<TilemapWorld>>,
}

impl Dialog for TilesetDialog {
    fn title(&self) -> &'static str {
        "Tilesets"
    }

    fn view<'a>(&'a self, theme: &Theme) -> iced::Element<'a, Message, Theme, Renderer> {
        let selected_tileset = self.tilesets.get(self.selected_index);

		let item_height = globals::PIXEL_SIZE * 24.0;

        container(
            column![
                row([
                    inset_content_container(
                        custom_scrollable(
                            ReorderableList::new(&self.tilesets, 30.0, item_height, Id::new("tilesets"))
                                .selected_index(self.selected_index)
                                .on_selected(|index|
                                    Message::Dialog(
                                        DialogsEvent::UpdateDialog(
                                            Arc::new(TilesetDialogEvent::SelectItem(index))
                                        )
                                    )
                                ),
                            theme
                        ).y_step_size(item_height),
                        theme
                    )
                        .width(Length::FillPortion(1))
                        .height(Length::Fill)
                        .clip(true)
						.pad_border(true)
                        .into(),

                    Space::new().width(5.0).into(),

                    container(
                        property_editor::view(
                            selected_tileset.map(|l| l.get_properties(None)),
                            theme
                        )
                    )
                        .width(Length::FillPortion(1))
                        .height(Length::Fill)
                        .into(),
                ]),

                row![
                    container(
                        default_button(
                            svg(ASSETS.svgs["add"].clone()).width(Length::Fixed(30.0))
                        ).on_press(
                            Message::Dialog(
                                DialogsEvent::UpdateDialog(Arc::new(TilesetDialogEvent::NewItem))
                            )
                        )
                    )
                        .align_x(Horizontal::Left)
                        .width(Length::FillPortion(1)),
                    container(
                        default_button(
                            svg(ASSETS.svgs["check"].clone()).width(Length::Fixed(30.0))
                        ).on_press(
                            Message::Dialog(
                                DialogsEvent::UpdateDialog(Arc::new(TilesetDialogEvent::Save))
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
        let tileset_event_maybe = event.downcast_ref::<TilesetDialogEvent>();

        if let Some(tileset_event) = tileset_event_maybe {
            match tileset_event {
                TilesetDialogEvent::NewItem => {
                    let tileset_data = load_tileset(self.world.borrow().save_path.as_ref());

                    if let Some(tileset) = tileset_data {
                        return Task::done(
                            Message::Dialog(
                                DialogsEvent::UpdateDialog(
                                    Arc::new(TilesetDialogEvent::AddItem(tileset))
                                )
                            )
                        );
                    }
                }
                TilesetDialogEvent::AddItem(item) => {
                    self.tilesets.push(item.clone());

                    return Task::map(
                        operate(list_operations::add_list_item(Id::new("tilesets"))),
                        |_| Message::None
                    );
                }
                TilesetDialogEvent::SelectItem(index) => {
                    self.selected_index = *index;
                }
                TilesetDialogEvent::Save => {
                    log!("Updating Tilesets!");
                    let operation = list_operations::get_list_order(Id::new("tilesets"));

                    return Task::map(operate(operation), |order|
                        Message::Dialog(
                            DialogsEvent::UpdateDialog(Arc::new(TilesetDialogEvent::Saved(order)))
                        )
                    ).chain(Task::done(Message::Tileset(TilesetEvent::UpdateSelection)));
                }
                TilesetDialogEvent::Saved(order) => {
                    let inits;

                    let mut world = self.world.borrow_mut();

                    let tileset_collection = &mut world.tilesets;

                    inits = tileset_collection.set_tilesets(self.tilesets.clone());

                    tileset_collection.reorder_tilesets(order);

                    drop(world);
                    return inits
                        .chain(Task::done(Message::Dialog(DialogsEvent::CloseDialogs)))
                        .chain(Task::done(Message::State(StateEvent::SaveState)));
                }
                TilesetDialogEvent::UpdateProperty(id, property) => {
                    for tileset in &mut self.tilesets {
                        if tileset.id == *id {
                            tileset.update_property(property);
                            break;
                        }
                    }
                }
                TilesetDialogEvent::ToggleOpened(id, group) => {
                    for tileset in &mut self.tilesets {
                        if tileset.id == *id {
                            tileset.toggle_group_open(group.clone());
                        }
                    }
                }
            }
        }

        Task::none()
    }
}
