use std::{ cell::RefCell, rc::Rc };

use iced::widget::{ column, container, text };

use crate::{
    Message,
    tilemap::tilemap_world::TilemapWorld,
    updating::dialog::DialogsEvent,
    widgets::{ dialog_panel::Dialog, primatives::button::button },
};

pub struct SettingsDialog {
    #[allow(dead_code)]
    pub world: Rc<RefCell<TilemapWorld>>,
}

impl Dialog for SettingsDialog {
    fn view<'a>(&'a self) -> iced::Element<'a, crate::Message, iced::Theme, iced::Renderer> {
        container(
            column![
                "Settings",
                "Insert Settings Stuff Here",
                button(text!("Close"), |theme| theme.palette().primary, false).on_press(
                    Message::Dialog(DialogsEvent::CloseDialogs)
                )
            ]
        )
            .width(600)
            .height(600)
            .into()
    }
}
