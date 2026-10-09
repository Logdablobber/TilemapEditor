use std::{cell::RefCell, rc::Rc};

use iced::{Length, Renderer, Theme, advanced::graphics::core::Element, alignment::Horizontal, widget::{Id, button, column, container, row, Space}};

use crate::{Message, tilemap::{layer_definition::LayerDefinition, tilemap_world::TilemapWorld}, updating::{dialog::{DialogEvent, LayerDialogEvent}, tilemap::TilemapEvent, tileset::TilesetEvent}, widgets::{property_editor::{property_editor, property::HasProperties as _}, reorderable_list::reorderable_list::ReorderableList}};

pub fn view<'a>(selected_index: usize, layers: &'a Vec<LayerDefinition>) -> Element<'a, Message, Theme, Renderer> {
	let selected_layer = layers.get(selected_index);

	container(
		column![
			"Layers",

			row![
				container(
					ReorderableList::new(layers, 30.0, 30.0, Id::new("layers"))
						.selected_index(selected_index)
						.on_selected(|index| Message::Dialog(DialogEvent::LayerDialog(LayerDialogEvent::SelectItem(index))))
				).width(Length::FillPortion(1)).height(Length::Fill),

				Space::new().width(5.0),
				
				container(property_editor::view(selected_layer.map(|l| l.get_properties()))).width(Length::FillPortion(1)).height(Length::Fill)
			],

			button("Add Layer").on_press(Message::Dialog(DialogEvent::LayerDialog(LayerDialogEvent::NewItem))),
			button("Save").on_press(Message::Dialog(DialogEvent::LayerDialog(LayerDialogEvent::Save))),
			button("Cancel").on_press(Message::Dialog(DialogEvent::CloseDialogs))
		].align_x(Horizontal::Center)
	).width(Length::Fixed(600.0)).height(Length::Fixed(400.0)).into()
}