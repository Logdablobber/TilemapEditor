use iced::{
    Element,
    Length,
    Padding,
    mouse,
    widget::{ Space, column, mouse_area, row },
};

use crate::{ InputEvent, Message, widgets::primitives::custom_container::extruded_container };

pub fn panel<'a>(
    child: Element<'a, Message, iced::theme::Theme, iced::Renderer>,
    padding: Padding,
    width: f32,
    vertical_padding: f32,
    horizontal_offset: f32,
    height: Length
) -> Element<'a, Message, iced::theme::Theme, iced::Renderer> {
    row![
        Space::new().width(horizontal_offset),
        column![
            Space::new().height(vertical_padding),

            mouse_area(
                extruded_container(child)
                    .width(Length::Fixed(width))
                    .height(height)
                    .padding(padding)
                    .clip(true)
            )
                .on_scroll(|delta| Message::Input(InputEvent::ScrollEvent(delta)))
                .on_press(
                    Message::Input(
                        InputEvent::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Left))
                    )
                )
                .on_release(
                    Message::Input(
                        InputEvent::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Left))
                    )
                )
                .on_middle_press(
                    Message::Input(
                        InputEvent::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Middle))
                    )
                )
                .on_middle_release(
                    Message::Input(
                        InputEvent::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Middle))
                    )
                )
                .on_right_press(
                    Message::Input(
                        InputEvent::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Right))
                    )
                )
                .on_right_release(
                    Message::Input(
                        InputEvent::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Right))
                    )
                )
                .on_move(|pos| Message::Input(InputEvent::MoveEvent(pos))),
            // these are mainly to consume the events
            // so other widgets don't recieve them

            Space::new().height(vertical_padding)
        ]
    ].into()
}
