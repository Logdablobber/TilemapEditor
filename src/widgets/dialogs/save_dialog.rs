use iced::widget::{ column, container, text };

use crate::{
    Message,
    updating::{ dialog::DialogsEvent, world::WorldEvent },
    widgets::{ dialog_panel::Dialog, primatives::button::button },
};

pub struct SaveDialog {}

impl Dialog for SaveDialog {
    fn view<'a>(&'a self) -> iced::Element<'a, crate::Message, iced::Theme, iced::Renderer> {
        container(
            column![
                "Save",

                button(text!("Save"), |theme| theme.palette().primary, false).on_press(
                    Message::World(WorldEvent::SaveToFile(true))
                ),

                button(text!("Save As"), |theme| theme.palette().primary, false).on_press(
                    Message::World(WorldEvent::SaveToFile(false))
                ),

                button(text!("Close"), |theme| theme.palette().warning, false).on_press(
                    Message::Dialog(DialogsEvent::CloseDialogs)
                )
            ]
        )
            .width(600)
            .height(400)
            .into()
    }
}
