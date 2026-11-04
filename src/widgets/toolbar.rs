use iced::{
    Element,
    Length,
    Padding,
    Radians,
    Rotation,
    alignment::{ Horizontal, Vertical },
    widget::{ Space, column, container, svg },
};
use iced_anim::{ Animated, animation::animation };

use crate::{
    ASSETS,
    Message,
    tile_selection::TileSelection,
    updating::{ animation::AnimationEvent, tilemap::TilemapEvent, world::WorldEvent },
    widgets::primitives::{ button::button, panel::panel },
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
                ),
                |theme| theme.extended_palette().primary.base.color,
                false
            )
                .padding(Padding::new(2.0))
                .on_press(Message::Tilemap(TilemapEvent::ToggleBrushSelector))
                .width(Length::Fill)
                .height(Length::Fixed(30.0)),

            Space::new().height(spacing),

            button(
                container(svg(ASSETS.svgs["square-dashed"].clone()).width(Length::Fixed(40.0)))
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
                |theme| theme.extended_palette().primary.base.color,
                selection_enabled

            )
                .padding(Padding::new(2.0))
                .on_press(Message::World(WorldEvent::ToggleSelectionMode))
                .width(Length::Fill)
                .height(Length::Fixed(30.0)),

            Space::new().height(spacing),

            button(
                container(svg(ASSETS.svgs["dice"].clone()).width(Length::Fixed(30.0)))
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
                |theme| theme.extended_palette().primary.base.color,
                random_enabled
            )
                .padding(Padding::new(2.0))
                .on_press(Message::World(WorldEvent::ToggleRandom))
                .width(Length::Fill)
                .height(Length::Fixed(30.0))
        ].into(),
        Padding::new(5.0),
        width,
        20.0,
        horizontal_offset,
        Length::Shrink
    )
}
