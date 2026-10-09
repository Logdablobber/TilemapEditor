use std::fmt::Display;

use iced::advanced::graphics::text::cosmic_text::skrifa::raw::tables::colr::Layer;
use serde::{Deserialize, Serialize};

use crate::{Message, tilemap::tilemap_layer::{Layer as _, TilemapLayer}, updating::dialog::{DialogEvent, LayerDialogEvent}, utils::{funcs::reorder, id}, widgets::property_editor::property::{HasProperties, Property, PropertyGroup, PropertyType}};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub enum LayerType {
	None,
	#[default]
	TileLayer,
	ObjectLayer
}

impl LayerType {
	pub fn is_same(&self, other: &TilemapLayer) -> bool {
		match self {
			LayerType::None => false,
			LayerType::TileLayer => other.is_tile_layer(),
			LayerType::ObjectLayer => todo!()
		}
	}
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct LayerDefinition {
	pub name: String,
	pub id: u32,
	pub layer_type: LayerType
}

impl LayerDefinition {
	pub fn new(name: String, layer_type: LayerType) -> Self {
		Self {
			name: name,
			id: id::bump_id(),
			layer_type: layer_type,
		}
	}
}

impl Display for LayerDefinition {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str(&self.name)
	}
}

impl HasProperties for LayerDefinition {
	fn get_properties(&self) -> Vec<PropertyGroup> {

		vec![
			PropertyGroup {
				name: "Layer".to_string(),
				properties: vec![
					Property::new(
						self.id.clone(), 
						"Name", 
						PropertyType::String(self.name.clone()), 
						Some(Box::new(|id, new_value| {
							Message::Dialog(DialogEvent::LayerDialog(LayerDialogEvent::UpdateProperty(id, new_value)))
						}))
					),
					Property::new(
						self.id.clone(),
						"Id",
						PropertyType::Uint(self.id.to_string()),
						None
					)
				]
			}
		]
	}
	
	fn update_property(&mut self, value: Property) {
		match value.name.as_str() {
			"Name" => {
				if let PropertyType::String(new_name) = value.value {
					self.name = new_name;
				}
			},
			_ => {
				println!("Unknown layer property '{}'", value.name)
			}
		}
	}	
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct LayerDefinitionCollection {
	layers: Vec<LayerDefinition>,
	current_id: u32,
}

impl LayerDefinitionCollection {
	pub fn new() -> Self {
		Self {
			layers: vec![],
			current_id: 0
		}
	}

	pub fn add_layer(&mut self, name: String, layer_type: LayerType) {
		self.layers.push(LayerDefinition { name, id: self.current_id, layer_type });

		self.current_id += 1;
	}

	pub fn get_layer_name(&self, id: u32) -> Option<&String> {
		self.layers.iter().find_map(|layer| {
			if layer.id == id {
				return Some(&layer.name);
			}
			None
		})
	}

	pub fn get_layer(&self, index: usize) -> &LayerDefinition {
		&self.layers[index]
	}

	pub fn get_layer_names(&self) -> Vec<String> {
		self.layers.iter().map(|layer| layer.name.clone()).collect()
	}

	pub fn get_layers(&self) -> &Vec<LayerDefinition> {
		&self.layers
	}

	pub fn set_layers(&mut self, layers: Vec<LayerDefinition>) {
		self.layers = layers;
	}

	pub fn reorder_layers(&mut self, order: Vec<usize>) {
		self.layers.reorder(order);
	}

	pub fn count(&self) -> usize {
		self.layers.len()
	}
}