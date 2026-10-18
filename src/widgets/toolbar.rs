use iced::{Border, Element, Length, Padding, Shadow, Theme, alignment::{Horizontal, Vertical}, border::Radius, widget::{Button, Image, Space, button, column, container, image::FilterMethod}};

use crate::{ASSETS, Message, tile_selection::TileSelection, updating::world::WorldEvent, widgets::panel::panel};

pub fn view<'a>(tile_selection: &TileSelection, horizontal_offset: f32, spacing: f32) -> Element<'a, Message> {

	let random_enabled = tile_selection.random_enabled;
	let selection_enabled = tile_selection.selection_enabled;

	panel(column![
		Button::new(
			container(Image::new(&ASSETS.images["selection-icon"]).expand(true).content_fit(iced::ContentFit::Contain).filter_method(FilterMethod::Nearest))
				.align_x(Horizontal::Center)
				.align_y(Vertical::Center)
		)
			.padding(Padding::new(2.0))
			.on_press(Message::World(WorldEvent::ToggleSelectionMode))
			.width(Length::Fill).height(Length::Fixed(40.0))
			.style(move |theme: &Theme, _status| {
				let palette = if selection_enabled {
					theme.extended_palette().primary.weak
				} else {
					theme.extended_palette().primary.base
				};

				button::Style { 
					background: Some(palette.color.into()), 
					text_color: palette.text, 
					border: Border::default().rounded(Radius::new(3.0)), 
					shadow: Shadow::default(), 
					snap: false, 
				}
			}),

		Space::new().height(spacing),

		Button::new(
			container(Image::new(&ASSETS.images["dice-icon"]).expand(true).content_fit(iced::ContentFit::Contain).filter_method(FilterMethod::Nearest))
				.align_x(Horizontal::Center)
				.align_y(Vertical::Center)
		)	
			.padding(Padding::new(2.0))
			.on_press(Message::World(WorldEvent::ToggleRandom))
			.width(Length::Fill).height(Length::Fixed(40.0))
			.style(move |theme: &Theme, _status| {
				let palette = if random_enabled {
					theme.extended_palette().primary.weak
				} else {
					theme.extended_palette().primary.base
				};

				button::Style { 
					background: Some(palette.color.into()), 
					text_color: palette.text, 
					border: Border::default().rounded(Radius::new(3.0)), 
					shadow: Shadow::default(), 
					snap: false, 
				}
			}),

	].into(), Padding::new(5.0), 50.0, 20.0, horizontal_offset, Length::Shrink)
}