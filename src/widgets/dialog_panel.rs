use std::any;

use iced::{
    Background, Border, Color, Element, Length, Rectangle, Renderer, Task, Theme, Vector, alignment::Horizontal, widget::{ Space, button, column, container, float, mouse_area, row, svg, text },
};

use crate::{ ASSETS, Message, updating::dialog::DialogsEvent, utils::globals, widgets::primitives::custom_container::extruded_container };

pub trait Dialog {
    fn title(&self) -> &'static str;

    fn view<'a>(&'a self) -> Element<'a, Message, Theme, Renderer>;

    fn update(&mut self, _event: &dyn any::Any) -> Task<Message> {
        Task::none()
    }
}

pub fn view<'a>(
    title: &'static str,
    dialog: &'a dyn Dialog
) -> Element<'a, Message, Theme, Renderer> {
    const LIGHT_GRAY: Background = Background::Color(iced::Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.5,
    });

    const CLOSE_BUTTON_SIZE: f32 = 30.0;

    mouse_area(
        container(
            float(
                extruded_container(
                    column![
                        row![
                            Space::new().width(CLOSE_BUTTON_SIZE),
                            container(text(title).font(globals::FONT)).align_x(Horizontal::Center).width(Length::Fill),
                            button(svg(ASSETS.svgs["cross-small"].clone()).width(CLOSE_BUTTON_SIZE))
                                .style(|_, _| {
                                    button::Style {
                                        background: None,
                                        border: Border::default().color(Color::TRANSPARENT),
                                        ..Default::default()
                                    }
                                })
                                .on_press(Message::Dialog(DialogsEvent::CloseDialogs))
                        ],
                        dialog.view()
                    ]
                )
                    .width(Length::Shrink)
                    .height(Length::Shrink)
                    .padding(globals::PIXEL_SIZE * 5.0)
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
