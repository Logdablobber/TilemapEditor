use iced::widget::{ column, container, text };

use crate::{
    Message,
    updating:: world::WorldEvent ,
    widgets::{ dialog_panel::Dialog, primitives::button::button },
};

pub struct SaveDialog {}

impl Dialog for SaveDialog {
	fn title(&self) -> &'static str {
		"Save"
	}

    fn view<'a>(&'a self) -> iced::Element<'a, crate::Message, iced::Theme, iced::Renderer> {
        container(
            column![
                button(text!("Save"), |theme| theme.palette().primary, false).on_press(
                    Message::World(WorldEvent::SaveToFile(true))
                ),

                button(text!("Save As"), |theme| theme.palette().primary, false).on_press(
                    Message::World(WorldEvent::SaveToFile(false))
                )
            ]
        )
            .width(600)
            .height(400)
            .into()
    }
}
