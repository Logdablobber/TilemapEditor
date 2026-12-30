use std::any;

use iced::{
    Background, Element, Length, Rectangle, Renderer, Task, Vector, alignment::Horizontal, widget::{ Space, column, container, float, mouse_area, row, svg, text },
};

use crate::{
    ASSETS, Message, theme::Theme, updating::dialog::DialogsEvent, utils::globals, widgets::primitives::{ custom_container::{custom_container, extruded_container}, default_button::default_button },
};

pub trait Dialog {
    fn title(&self) -> &'static str;

    fn view<'a>(&'a self, _theme: &Theme) -> Element<'a, Message, Theme, Renderer>;

	fn init(&mut self) -> Task<Message> {
		Task::none()
	}

	fn deinit(&mut self) -> Task<Message> {
		Task::none()
	}

    fn update(&mut self, _event: &dyn any::Any) -> Task<Message> {
        Task::none()
    }
}

pub fn view<'a>(
    title: &'static str,
    dialog: &'a dyn Dialog,
	theme: &Theme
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
                custom_container(
                    column![
                        row([
                            Space::new().width(CLOSE_BUTTON_SIZE).into(),
                            container(text(title).font(globals::FONT))
                                .align_x(Horizontal::Center)
                                .width(Length::Fill)
                                .into(),
                            default_button(
                                svg(ASSETS.svgs["cross-small"].clone()).width(CLOSE_BUTTON_SIZE)
                            )
                                .on_press(Message::Dialog(DialogsEvent::CloseDialogs))
                                .into(),
                        ]),
                        dialog.view(theme)
                    ],
                )
					.style(extruded_container)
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
