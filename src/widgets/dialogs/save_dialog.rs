use iced::widget::{ column, container, text };

use crate::{
    Message,
    theme::Theme,
    updating::world::WorldEvent,
    widgets::{ dialog_panel::Dialog, primitives::default_button::default_button },
};

pub struct SaveDialog {}

impl Dialog for SaveDialog {
    fn title(&self) -> &'static str {
        "Save"
    }

    fn view<'a>(&'a self, _theme: &Theme) -> iced::Element<'a, Message, Theme, iced::Renderer> {
        container(
            column([
                default_button(text("Save"))
                    .on_press(Message::World(WorldEvent::SaveToFile(true)))
                    .into(),

                default_button(text("Save As"))
                    .on_press(Message::World(WorldEvent::SaveToFile(false)))
                    .into(),
            ])
        )
            .width(600)
            .height(400)
            .into()
    }
}
