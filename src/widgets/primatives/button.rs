use iced::{ Element, Theme, widget::Button };

use crate::Message;

pub fn button<'a>(content: impl Into<Element<'a, Message, Theme>>) -> Button<'a, Message> {
    // TODO: add styling
    Button::new(content)
}
