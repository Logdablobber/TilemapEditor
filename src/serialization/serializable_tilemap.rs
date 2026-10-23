use std::{cell::RefCell, rc::Rc};

use serde::{ Serialize, Deserialize };

use crate::{serialization::serializable_layer::SerializableLayer, tilemap::{layer_definition::LayerDefinitionCollection, tilemap::Tilemap}, utils::id::ID};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableTilemap {
	pub name: String,
	pub id: ID,
	pub layers: Vec<SerializableLayer>,
	pub x: i32,
	pub y: i32,
	pub width: usize,
	pub height: usize,
	pub tile_width: usize,
	pub tile_height: usize,
}

impl SerializableTilemap {
	pub fn as_nonserializable(self, layer_defs: Rc<RefCell<LayerDefinitionCollection>>) -> Tilemap {
	
		Tilemap { 
			name: self.name.clone(), 
			id: self.id,
			layers: self.layers.into_iter().map(|x| x.as_nonserializable(layer_defs.clone())).collect(), 
			x: self.x, 
			y: self.y,
			width: self.width,
			height: self.height, 
			properties: vec![] // TODO: Add properties
		}
	}
}