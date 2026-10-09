use iced::{Border, Element, Length, Padding, Shadow, Theme, widget::{Space, button, column}};

use crate::{Message, tile_selection::TileSelection, updating::{tilemap::TilemapEvent, world::WorldEvent}, widgets::panel::panel};

pub fn view<'a>(tile_selection: &TileSelection, horizontal_offset: f32, spacing: f32) -> Element<'a, Message> {

	let random_enabled = tile_selection.random_enabled;
	let selection_enabled = tile_selection.selection_enabled;

	panel(column![
		button("S").on_press(Message::World(WorldEvent::ToggleSelectionMode))
			.width(Length::Fill)
			.style(move |theme: &Theme, _status| {
				let palette = if selection_enabled {
					theme.extended_palette().primary.weak
				} else {
					theme.extended_palette().primary.base
				};

				button::Style { 
					background: Some(palette.color.into()), 
					text_color: palette.text, 
					border: Border::default(), 
					shadow: Shadow::default(), 
					snap: false, 
				}
			}),

		Space::new().height(spacing),

		button("R").on_press(Message::World(WorldEvent::ToggleRandom))
			.width(Length::Fill)
			.style(move |theme: &Theme, _status| {
				let palette = if random_enabled {
					theme.extended_palette().primary.weak
				} else {
					theme.extended_palette().primary.base
				};

				button::Style { 
					background: Some(palette.color.into()), 
					text_color: palette.text, 
					border: Border::default(), 
					shadow: Shadow::default(), 
					snap: false, 
				}
			}),

	].into(), Padding::new(10.0), 50.0, 20.0, horizontal_offset, Length::Shrink)
}