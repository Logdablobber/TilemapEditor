use std::{cell::RefCell, rc::Rc};

use iced::{Length, Renderer, Theme, advanced::graphics::core::Element, alignment::Horizontal, widget::{Id, button, column, container, text}};

use crate::{Message, tilemap::tilemap::TilemapWorld, updating::{dialog::DialogEvent, tileset::TilesetEvent}, widgets::reorderable_list::reorderable_list::ReorderableList};

pub fn view<'a>(world: Rc<RefCell<TilemapWorld>>) -> Element<'a, Message, Theme, Renderer> {

	let world = world.borrow();

	let tilesets: Vec<_> = world.tilesets.get_tileset_names().into_iter().map(|name: String| text(name.clone()).into()).collect();

	container(
		column![
			"Tilesets",

			ReorderableList::new(tilesets, 30.0, 30.0, Id::new("tilesets")),

			button("Save").on_press(Message::Tileset(TilesetEvent::UpdateTilesets)),
			button("Cancel").on_press(Message::Dialog(DialogEvent::CloseDialogs))
		].align_x(Horizontal::Center)
	).width(Length::Fixed(600.0)).height(Length::Fixed(400.0)).into()
}