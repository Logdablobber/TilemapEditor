use iced::{ Border, Color, Element, Length, Theme, widget::{Button, button::{Status, Style}, column, row} };

use crate::{Message, utils::extensions::color::blend_mul};

pub fn button<'a>(
        content: impl Into<Element<'a, Message, Theme>>, 
        color: impl Fn(&Theme) -> Color + 'static,
        override_pressed: bool
    ) -> Button<'a, Message> {
    // TODO: add styling
    Button::new(content).style(move |theme, status| {
        let color = if override_pressed {
            color(theme).blend_mul(&theme.extended_palette().background.weak.color).into()
        } else {
            match status {
                Status::Disabled => {
                    color(theme).blend_mul(&theme.palette().background).into()
                },
                Status::Active => {
                    color(theme).into()
                },
                Status::Hovered => {
                    color(theme).blend_mul(&theme.extended_palette().background.strong.color).into()
                },
                Status::Pressed => {
                    color(theme).blend_mul(&theme.extended_palette().background.weak.color).into()
                }
            }
        };

        Style {
            background: Some(color),
            text_color: theme.extended_palette().primary.base.text,
            border: Border::default().color(theme.extended_palette().background.weakest.color).width(1.0),
            snap: true,
            ..Default::default()
        }
    })
}

pub fn button_group<'a>(
        buttons: impl IntoIterator<Item = Button<'a, Message>>,
        horizontal: bool,
        small_size: Length // height when horizontal, width when vertical
    ) -> Element<'a, Message> {
    if horizontal {
        row(buttons.into_iter().map(|button| button.width(Length::FillPortion(1)).height(Length::Fill).into())).height(small_size).into()
    } else {
        column(buttons.into_iter().map(|button| button.height(Length::FillPortion(1)).width(Length::Fill).into())).width(small_size).into()
    }
}