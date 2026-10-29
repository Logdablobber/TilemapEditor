use iced::{
    Border,
    Element,
    Length,
    Padding,
    Shadow,
    Theme,
    alignment::{ Horizontal, Vertical },
    border::Radius,
    widget::{ self, Column, Space, container, image, svg },
};

use crate::{
    Message,
    brush::tile_brush::{ BrushIcon, TileBrush },
    updating::tilemap::TilemapEvent,
    widgets::primatives::{ button::button, panel::panel },
};

pub fn view<'a>(
    brushes: &Vec<Box<dyn TileBrush>>,
    selected_brush: usize,
    horizontal_offset: f32,
    spacing: f32,
    width: f32
) -> Element<'a, Message, Theme> {
    let mut contents = Vec::with_capacity(brushes.len() * 2 - 1);

    for i in 0..brushes.len() {
        if i != 0 {
            contents.push(Space::new().height(spacing).into());
        }

        let icon = brushes[i].get_icon();

        let button_content: Element<'a, Message> = match icon {
            BrushIcon::Image(handle) =>
                image(handle).width(Length::Fixed(width)).height(Length::Fixed(width)).into(),
            BrushIcon::Svg(handle) =>
                svg(handle).width(Length::Fixed(width)).height(Length::Fixed(width)).into(),
        };

        let selected = selected_brush == i;

        let button = button(
            container(button_content).align_x(Horizontal::Center).align_y(Vertical::Center)
        )
            .padding(Padding::new(2.0))
            .on_press(Message::Tilemap(TilemapEvent::SetBrushIndex(i)))
            .height(Length::Fixed(30.0))
            .style(move |theme: &Theme, _status| {
                let palette = if selected {
                    theme.extended_palette().primary.weak
                } else {
                    theme.extended_palette().primary.base
                };

                widget::button::Style {
                    background: Some(palette.color.into()),
                    text_color: palette.text,
                    border: Border::default().rounded(Radius::new(4.0)),
                    shadow: Shadow::default(),
                    snap: false,
                }
            });

        contents.push(button.into());
    }

    panel(
        Column::from_vec(contents).into(),
        Padding::new(5.0),
        width,
        20.0,
        horizontal_offset,
        Length::Shrink
    )
}
