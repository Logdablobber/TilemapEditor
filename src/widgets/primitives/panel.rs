use iced::{ Element, Length, Padding, mouse, widget::{ Space, column, mouse_area, row } };

use crate::{
    InputEvent,
    Message,
    theme::Theme,
    utils::extensions::padding::add as _,
    widgets::primitives::custom_container::{ custom_container, extruded_container },
};

pub fn panel<'a, Renderer>(
    child: Element<'a, Message, Theme, Renderer>,
    padding: Padding,
    width: f32,
    vertical_padding: f32,
    horizontal_offset: f32,
    height: Length,
    theme: &Theme
) -> Element<'a, Message, Theme, Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a
{
    row![
        Space::new().width(horizontal_offset),
        column![
            Space::new().height(vertical_padding),

            mouse_area(
                custom_container(child)
                    .style(extruded_container)
                    .width(Length::Fixed(width))
                    .height(height)
                    .padding(padding.add(&theme.extruded_border.as_ref().unwrap().get_size())) // TODO: make this default to something else if EB doesn't exist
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
            // so other widgets don't receive them

            Space::new().height(vertical_padding)
        ]
    ].into()
}
