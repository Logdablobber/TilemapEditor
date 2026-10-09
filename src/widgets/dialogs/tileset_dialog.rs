
use iced::{Length, Renderer, Theme, advanced::graphics::core::Element, alignment::Horizontal, widget::{Id, Space, button, column, container, row}};

use crate::{Message, tilesets::tileset::TilesetData, updating::dialog::{DialogEvent, TilesetDialogEvent}, widgets::{property_editor::{property::HasProperties as _, property_editor}, reorderable_list::reorderable_list::ReorderableList}};

pub fn view<'a>(selected_index: usize, tilesets: &'a Vec<TilesetData>) -> Element<'a, Message, Theme, Renderer> {

	let selected_tileset = tilesets.get(selected_index);

	container(
		column![
			"Tilesets",

			row![
				container(
					ReorderableList::new(tilesets, 30.0, 30.0, Id::new("tilesets"))
						.selected_index(selected_index)
						.on_selected(|index| Message::Dialog(DialogEvent::TilesetDialog(TilesetDialogEvent::SelectItem(index))))
				).width(Length::FillPortion(1)).height(Length::Fill),	

				Space::new().width(5.0),

				container(property_editor::view(selected_tileset.map(|l| l.get_properties()))).width(Length::FillPortion(1)).height(Length::Fill)
			],

			button("Load PNG").on_press(Message::Dialog(DialogEvent::TilesetDialog(TilesetDialogEvent::NewItem))),
			button("Save").on_press(Message::Dialog(DialogEvent::TilesetDialog(TilesetDialogEvent::Save))),
			button("Cancel").on_press(Message::Dialog(DialogEvent::CloseDialogs))
		].align_x(Horizontal::Center)
	).width(Length::Fixed(600.0)).height(Length::Fixed(400.0)).into()
}