use std::{ cell::RefCell, rc::Rc, sync::Arc };

use iced::{
    Length, Renderer, Task, Theme, advanced::widget::operate, alignment::Horizontal, widget::{ Id, Space, column, container, row, scrollable, svg },
};

use crate::{
    ASSETS,
    Message,
    log,
    tilemap::{ object_definition::ObjectDefinition, tilemap_world::TilemapWorld },
    updating::{ dialog::{ DialogEvent, DialogsEvent }, state::StateEvent },
    utils::{ globals, id::{ self, ID } },
    widgets::{
        dialog_panel::Dialog,
        operations::list_operations,
        primitives::{ button::button, reorderable_list::ReorderableList },
        property_editor::{ property::{ HasProperties as _, PropertyData }, property_editor },
    },
};

#[derive(Debug, Clone)]
pub enum ObjectDialogEvent {
    NewDefinition,

    SelectItem(usize),

    Save,
    Saved(Vec<usize>),

    UpdateProperty(ID, PropertyData),
    ToggleOpened(ID, String),
}

impl DialogEvent for ObjectDialogEvent {}

pub struct ObjectDialog {
    pub selected_index: usize,
    pub objects: Vec<ObjectDefinition>,
    pub world: Rc<RefCell<TilemapWorld>>,
}

impl Dialog for ObjectDialog {
    fn title(&self) -> &'static str {
        "Objects"
    }

    fn view<'a>(&'a self) -> iced::Element<'a, Message, Theme, Renderer> {
        let selected_object = self.objects.get(self.selected_index);

        container(
            column![
                row![
                    container(
                        scrollable(
                            ReorderableList::new(&self.objects, 30.0, 30.0, Id::new("objects"))
                                .selected_index(self.selected_index)
                                .on_selected(|index|
                                    Message::Dialog(
                                        DialogsEvent::UpdateDialog(
                                            Arc::new(ObjectDialogEvent::SelectItem(index))
                                        )
                                    )
                                )
                        ).direction(
                            scrollable::Direction::Vertical(scrollable::Scrollbar::default())
                        )
                    )
                        .width(Length::FillPortion(1))
                        .height(Length::Fill)
                        .style(container::bordered_box)
                        .clip(true),

                    Space::new().width(5.0),

                    container(
                        property_editor::view(selected_object.map(|l| l.get_properties(None)))
                    )
                        .width(Length::FillPortion(1))
                        .height(Length::Fill)
                ],

                row![
                    container(
                        button(
                            svg(ASSETS.svgs["add"].clone()).width(Length::Fixed(30.0)),
                            |theme| theme.palette().primary,
                            false
                        ).on_press(
                            Message::Dialog(
                                DialogsEvent::UpdateDialog(
                                    Arc::new(ObjectDialogEvent::NewDefinition)
                                )
                            )
                        )
                    )
                        .align_x(Horizontal::Left)
                        .width(Length::FillPortion(1)),
                    container(
                        button(
                            svg(ASSETS.svgs["check"].clone()).width(Length::Fixed(30.0)),
                            |theme| theme.palette().primary,
                            false
                        ).on_press(
                            Message::Dialog(
                                DialogsEvent::UpdateDialog(Arc::new(ObjectDialogEvent::Save))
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
        let dialog_event_maybe = event.downcast_ref::<ObjectDialogEvent>();

        if let Some(dialog_event) = dialog_event_maybe {
            match dialog_event {
                ObjectDialogEvent::NewDefinition => {
                    self.objects.push(
                        ObjectDefinition::new(
                            "new_object",
                            id::unique(),
                            globals::DEFAULT_TILE_WIDTH,
                            globals::DEFAULT_TILE_HEIGHT
                        )
                    );

                    return Task::map(
                        operate(list_operations::add_list_item(Id::new("objects"))),
                        |_| Message::None
                    );
                }
                ObjectDialogEvent::SelectItem(index) => {
                    self.selected_index = *index;
                }
                ObjectDialogEvent::Save => {
                    log!("Updating Layers!");

                    let operation = list_operations::get_list_order(Id::new("objects"));

                    return Task::map(operate(operation), |order|
                        Message::Dialog(
                            DialogsEvent::UpdateDialog(Arc::new(ObjectDialogEvent::Saved(order)))
                        )
                    );
                }
                ObjectDialogEvent::Saved(order) => {
                    let mut world = self.world.borrow_mut();
                    let mut obj_defs = world.obj_templates.borrow_mut();

                    obj_defs.set_objs(self.objects.clone());

                    obj_defs.reorder_objs(order);

                    drop(obj_defs);
                    world.update_layers();

                    let tasks = world.init();

                    return tasks
                        .chain(Task::done(Message::Dialog(DialogsEvent::CloseDialogs)))
                        .chain(Task::done(Message::State(StateEvent::SaveState)));
                }
                ObjectDialogEvent::UpdateProperty(id, property) => {
                    for object in &mut self.objects {
                        if object.id == *id {
                            object.update_property(property);
                            break;
                        }
                    }
                }
                ObjectDialogEvent::ToggleOpened(id, group) => {
                    for object in &mut self.objects {
                        if object.id == *id {
                            object.toggle_group_open(group.clone());
                            break;
                        }
                    }
                }
            }
        }

        Task::none()
    }
}
