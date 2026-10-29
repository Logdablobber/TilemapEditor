use iced::{
    Border,
    Element,
    Length,
    Padding,
    Radians,
    Rotation,
    Shadow,
    Theme,
    alignment::{ Horizontal, Vertical },
    border::Radius,
    widget::{ self, Space, column, container, svg },
};
use iced_anim::{ Animated, animation::animation };

use crate::{
    ASSETS,
    Message,
    tile_selection::TileSelection,
    updating::{ animation::AnimationEvent, tilemap::TilemapEvent, world::WorldEvent },
    widgets::primatives::{ button::button, panel::panel },
};

pub fn view<'a>(
    tile_selection: &TileSelection,
    horizontal_offset: f32,
    spacing: f32,
    brush_rotation: &'a Animated<f32>,
    width: f32
) -> Element<'a, Message> {
    let random_enabled = tile_selection.random_enabled;
    let selection_enabled = tile_selection.selection_enabled;

    panel(
        column![
            button(
                animation(
                    brush_rotation,
                    container(
                        svg(ASSETS.svgs["angle-right"].clone())
                            .width(Length::Fixed(40.0))
                            .rotation(Rotation::Floating(Radians(*brush_rotation.value())))
                    )
                        .align_x(Horizontal::Center)
                        .align_y(Vertical::Center)
                ).on_update(|value|
                    Message::Animation(AnimationEvent::BrushSelectorRotation(value))
                )
            )
                .padding(Padding::new(2.0))
                .on_press(Message::Tilemap(TilemapEvent::ToggleBrushSelector))
                .width(Length::Fill)
                .height(Length::Fixed(30.0))
                .style(move |theme: &Theme, _status| {
                    let palette = theme.extended_palette().primary.base;

                    widget::button::Style {
                        background: Some(palette.color.into()),
                        text_color: palette.text,
                        border: Border::default().rounded(Radius::new(4.0)),
                        shadow: Shadow::default(),
                        snap: false,
                    }
                }),

            Space::new().height(spacing),

            button(
                container(svg(ASSETS.svgs["square-dashed"].clone()).width(Length::Fixed(40.0)))
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center)
            )
                .padding(Padding::new(2.0))
                .on_press(Message::World(WorldEvent::ToggleSelectionMode))
                .width(Length::Fill)
                .height(Length::Fixed(30.0))
                .style(move |theme: &Theme, _status| {
                    let palette = if selection_enabled {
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
                }),

            Space::new().height(spacing),

            button(
                container(svg(ASSETS.svgs["dice"].clone()).width(Length::Fixed(30.0)))
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center)
            )
                .padding(Padding::new(2.0))
                .on_press(Message::World(WorldEvent::ToggleRandom))
                .width(Length::Fill)
                .height(Length::Fixed(30.0))
                .style(move |theme: &Theme, _status| {
                    let palette = if random_enabled {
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
                })
        ].into(),
        Padding::new(5.0),
        width,
        20.0,
        horizontal_offset,
        Length::Shrink
    )
}
