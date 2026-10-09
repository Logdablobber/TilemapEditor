use std::{cell::RefCell, rc::Rc};

use iced::{Element, Length, Padding, Renderer, Theme, advanced::Widget, widget::{Space, button, column, container, row}};

use crate::{Message, tilemap::tilemap_world::TilemapWorld, updating::dialog::DialogEvent::{OpenLayerDialog, OpenTilesetDialog}, widgets::{layer_selector, nav_area::nav_area, panel::panel, tilemap_canvas::MapSelectionState, tileset_canvas::{TilesetCanvas, TilesetSelection}, tileset_selector}};

pub fn view<'a>(world: Rc<RefCell<TilemapWorld>>, 
				map_selection: &MapSelectionState,
				tileset_selection: &TilesetSelection,
				width: f32,
				padding: f32) -> Element<'a, Message> {

	let tileset_canvas = TilesetCanvas::view(world.clone(), tileset_selection.clone());

	panel(
		column![

			Space::new().height(10.0),

			row![
				button("Tileset").on_press(Message::Dialog(OpenTilesetDialog)).width(Length::Shrink),
				button("Layers").on_press(Message::Dialog(OpenLayerDialog)).width(Length::Shrink)
			],

			Space::new().height(10.0),

			layer_selector::view(world.clone(), map_selection, 20.0),

			Space::new().height(10.0),
			
			tileset_selector::view(world.clone(), tileset_selection),

			Space::new().height(10.0),

			container(
				nav_area(Box::new(tileset_canvas) as Box<dyn Widget<Message, Theme, Renderer>>)
				//.max_offset(Vector::ZERO)
			).width(Length::Fill).height(Length::Fill).clip(true)
		].into(), 
		Padding::new(10.0), 
		width,
		padding,
		padding,
		Length::Fill)
}