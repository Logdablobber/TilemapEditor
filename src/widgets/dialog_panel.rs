use std::any;

use iced::{
    Background,
    Element,
    Length,
    Rectangle,
    Renderer,
    Task,
    Theme,
    Vector,
    widget::{ container, float, mouse_area },
};

use crate::Message;

pub trait Dialog {
    fn view<'a>(&'a self) -> Element<'a, Message, Theme, Renderer>;

    fn update(&mut self, _event: &dyn any::Any) -> Task<Message> {
        Task::none()
    }
}

pub fn view<'a>(dialog: &'a dyn Dialog) -> Element<'a, Message, Theme, Renderer> {
    const LIGHT_GRAY: Background = Background::Color(iced::Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.5,
    });

    mouse_area(
        container(
            float(
                container(dialog.view())
                    .style(|theme: &Theme| { container::rounded_box(theme) })
                    .width(Length::Shrink)
                    .height(Length::Shrink)
            ).translate(center)
        )
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| { container::background(LIGHT_GRAY) })
    )
        .on_press(Message::None)
        .on_release(Message::None)
        .on_right_press(Message::None)
        .on_right_release(Message::None)
        .on_middle_press(Message::None)
        .on_middle_release(Message::None)
        .on_scroll(|_| Message::None)
        .on_move(|_| Message::None)
        .into()
}

fn center(bounds: Rectangle, viewport: Rectangle) -> Vector {
    let x = (viewport.width - bounds.width) * 0.5;
    let y = (viewport.height - bounds.height) * 0.5;

    return Vector { x, y };
}
