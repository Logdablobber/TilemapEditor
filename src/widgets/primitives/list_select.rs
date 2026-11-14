use iced::{
    Element,
    Renderer,
    Theme,
    widget::{ Scrollable, column, mouse_area, scrollable::{ Direction, Scrollbar } },
};

use crate::Message;

pub fn view<'a>(
    elements: impl IntoIterator<Item = Element<'a, Message, Theme, Renderer>>,
    on_selected: impl Fn(usize) -> Message
) -> Element<'a, Message> {
    let mut i = 0;

    let items = elements.into_iter().map(|element| {
        let item = mouse_area(element).on_press(on_selected(i)).into();

        i += 1;

        item
    });

    Scrollable::new(column(items).clip(true))
        .direction(Direction::Vertical(Scrollbar::new()))
        .auto_scroll(true)
        .into()
}