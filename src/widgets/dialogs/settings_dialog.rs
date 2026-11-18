use std::{ cell::RefCell, rc::Rc };

use iced::widget::{ column, container, text };

use crate::{ theme::Theme, tilemap::tilemap_world::TilemapWorld, widgets::dialog_panel::Dialog };

pub struct SettingsDialog {
    #[allow(dead_code)]
    pub world: Rc<RefCell<TilemapWorld>>,
}

impl Dialog for SettingsDialog {
    fn title(&self) -> &'static str {
        "Settings"
    }

    fn view<'a>(&'a self, _theme: &Theme) -> iced::Element<'a, crate::Message, Theme, iced::Renderer> {
        container(column![text("Insert Settings Stuff Here")])
            .width(600.0)
            .height(400.0)
            .into()
    }
}
