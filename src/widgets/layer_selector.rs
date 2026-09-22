use std::{cell::RefCell, rc::Rc, sync::{Arc, Mutex}};

use iced::{Color, Element, Length, Renderer, Theme, widget::{Space, checkbox, column, container, mouse_area, row, text, text_input}};

use crate::{Message, TileEvent, tilemap::tilemap::TilemapWorld, widgets::tilemap_canvas::MapSelectionState};

pub fn view<'a>(world: Rc<RefCell<TilemapWorld>>, 
					map_selection: MapSelectionState,
					item_height: f32) -> Element<'a, Message> {

	let world = world.borrow();

	if map_selection.selected_map.is_none() {
		return Space::new().into();
	}

	let map = world.get_map(map_selection.selected_map.unwrap());

	if map.is_none() {
		return Space::new().into();
	}

	let map = map.unwrap();

	let mut items = Vec::with_capacity(map.layers.len());

	let selected_layer = map_selection.selected_layer.unwrap();

	for i in 0..map.layers.len() {
		let layer = &map.layers[i];

		let layer_id = layer.get_id();
		let enabled = layer.get_enabled();
		let name = layer.get_name();

		let selected = layer_id == selected_layer;

		let item: Element<'a, Message> = 
			mouse_area(
				container(
					row![
						checkbox::<Message, Theme, Renderer>(enabled).on_toggle(|value| Message::Tile(TileEvent::SetActiveLayerEnabled(value))),
						text(name)
					]
				)
				.style(move |theme: &Theme| {
				
					let background: iced::Color = if selected {
						theme.extended_palette().background.weaker.color
					} else {
						theme.extended_palette().background.base.color
					};

					container::background(background)
				})
				.width(Length::Fill)
				.height(Length::Fixed(item_height))
				).on_press(Message::Tile(TileEvent::SetActiveLayer(layer.get_id()))).into();
				// TODO: Fix this capturing events

		items.push(item);
	}

	column(items).into()
}