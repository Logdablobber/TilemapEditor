use iced::{
    Element,
    Length,
    Padding,
    alignment::{ Horizontal, Vertical },
    widget::{ Space, container, row, svg, image },
};

use crate::{
    ASSETS,
    Message,
    brush::tile_brush::{ BrushIcon, TileBrush },
    tile_selection::TileSelection,
    updating::{ tilemap::TilemapEvent, world::WorldEvent },
    utils::globals,
    widgets::primitives::default_button::default_button,
};

pub fn view<'a, Theme, Renderer>(
    tile_selection: &TileSelection,
    spacing: f32,
    icon_size: f32,
    brushes: &Vec<Box<dyn TileBrush>>,
    selected_brush: usize
)
    -> Element<'a, Message, Theme, Renderer>
    where
        Theme: iced::theme::Base + container::Catalog + svg::Catalog + 'a,
        Renderer: iced::advanced::Renderer +
            iced::advanced::graphics::geometry::Renderer +
            iced::advanced::svg::Renderer +
            iced::advanced::image::Renderer + 'a,
        <Renderer as iced::advanced::image::Renderer>::Handle: From<iced::advanced::image::Handle> + 'a
{
    let random_enabled = tile_selection.random_enabled;
    let selection_enabled = tile_selection.selection_enabled;

    let mut tools = Vec::with_capacity(brushes.len() * 2 - 1);

    for i in 0..brushes.len() {
        if i != 0 {
            tools.push(Space::new().width(spacing).into());
        }

        let icon = brushes[i].get_icon();

        let button_content: Element<'a, Message, Theme, Renderer> = match icon {
            BrushIcon::Image(handle) =>
                image(handle)
                    .width(Length::Fixed((icon_size * 3.0) / 4.0))
                    .height(Length::Fixed((icon_size * 3.0) / 4.0))
                    .into(),
            BrushIcon::Svg(handle) =>
                svg(handle)
                    .width(Length::Fixed((icon_size * 3.0) / 4.0))
                    .height(Length::Fixed((icon_size * 3.0) / 4.0))
                    .into(),
        };

        let selected = selected_brush == i;

        let button = default_button(
            container(button_content).align_x(Horizontal::Center).align_y(Vertical::Center)
        )
            .padding(Padding::new(globals::PIXEL_SIZE))
            .on_press(Message::Tilemap(TilemapEvent::SetBrushIndex(i)))
            .override_pressed(selected)
            .height(Length::Fixed(icon_size))
            .width(Length::Fixed(icon_size));

        tools.push(button.into());
    }

    row([
        row::Row::from_vec(tools).into(),

        Space::new().width(spacing).into(),

        default_button(
            container(svg(ASSETS.svgs["square-dashed"].clone()).width(Length::Fixed(icon_size)))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
        )
            .padding(Padding::new(globals::PIXEL_SIZE))
            .on_press(Message::World(WorldEvent::ToggleSelectionMode))
            .override_pressed(selection_enabled)
            .width(Length::Fixed(icon_size))
            .height(Length::Fixed(icon_size))
            .into(),

        Space::new().width(spacing).into(),

        default_button(
            container(
                svg(ASSETS.svgs["dice"].clone()).width(Length::Fixed((icon_size * 3.0) / 4.0))
            )
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
        )
            .padding(Padding::new(globals::PIXEL_SIZE))
            .on_press(Message::World(WorldEvent::ToggleRandom))
            .override_pressed(random_enabled)
            .width(Length::Fixed(icon_size))
            .height(Length::Fixed(icon_size))
            .into(),
    ]).into()
}
