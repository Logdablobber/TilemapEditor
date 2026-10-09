
use iced::{Background, Element, Length, Rectangle, Renderer, Theme, Vector, widget::{Space, container, float, mouse_area}};

use crate::{Message, tilemap::{layer_definition::LayerDefinition, tilemap_world::TilemapWorld}, tilesets::tileset::TilesetData, widgets::dialogs::{layer_dialog, tileset_dialog}};

#[derive(Default)]
pub enum DialogState {
	#[default]
	None,
	TilesetDialog(usize, Vec<TilesetData>),
	LayerDialog(usize, Vec<LayerDefinition>),
}

impl DialogState {
	pub fn is_none(&self) -> bool {
		matches!(*self, DialogState::None)
	}
}

pub fn view<'a>(state: &'a DialogState) -> Element<'a, Message, Theme, Renderer> {

	if matches!(state, DialogState::None) {
		return Space::new().into()
	}
				
	const LIGHT_GRAY: Background = Background::Color(iced::Color {r:0.0, g:0.0, b:0.0, a:0.5});

	mouse_area(container(
	
		float(container(get_dialog(state)).style(|theme: &Theme| {
			container::rounded_box(theme)
		}).width(Length::Shrink).height(Length::Shrink)
		).translate(center)

	).width(Length::Fill).height(Length::Fill).style(|_| {
	
		container::background(LIGHT_GRAY)
	}))
	.on_press(Message::None)
	.on_release(Message::None)
	.on_right_press(Message::None)
	.on_right_release(Message::None)
	.on_middle_press(Message::None)
	.on_middle_release(Message::None)
	.on_scroll(|_| Message::None)
	.on_move(|_| Message::None).into()
}

fn center(bounds: Rectangle, viewport: Rectangle) -> Vector {

	let x = (viewport.width - bounds.width) * 0.5;
	let y = (viewport.height - bounds.height) * 0.5;

	return Vector { x, y }
}

fn get_dialog<'a>(state: &'a DialogState) -> Element<'a, Message> {
	match state {
		DialogState::TilesetDialog(selected_index, tilesets) => {
		
			tileset_dialog::view(*selected_index, tilesets)
		},
		DialogState::LayerDialog(selected_index, layers) => {
		
			layer_dialog::view(*selected_index, layers)
		},
		_ => Space::new().into()
	}
}