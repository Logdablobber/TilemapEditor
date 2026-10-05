use iced::{Element, Length, Renderer, Theme, alignment::Horizontal, widget::{button, column, container, grid, text}};

use crate::{Message, updating::{dialog::DialogEvent, tileset::TilesetEvent}};

pub fn view<'a>() -> Element<'a, Message, Theme, Renderer> {

	container(
		column![
			"New Map",

			grid![
				text("Columns")
			],

			button("Save").on_press(Message::Tileset(TilesetEvent::UpdateTilesets)),
			button("Cancel").on_press(Message::Dialog(DialogEvent::CloseDialogs))
		].align_x(Horizontal::Center)
	).width(Length::Fixed(600.0)).height(Length::Fixed(400.0)).into()
}