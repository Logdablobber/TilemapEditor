

use std::{cell::RefCell, rc::Rc};

use serde::{ Serialize, Deserialize };
use crate::{log_err, serialization::serializable_object::SerializableObject, tilemap::{layer_definition::LayerDefinitionCollection, tilemap_layer::{TileLayer, TilemapLayer}}};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum SerializableLayer {
	SerializableTileLayer(SerializableTileLayer),
	SerializableObjectLayer(SerializableObjectLayer),
}

impl SerializableLayer {
	pub fn as_nonserializable(self, layer_defs: Rc<RefCell<LayerDefinitionCollection>>) -> TilemapLayer {
		match self {
			SerializableLayer::SerializableTileLayer(tile_layer) => {
				tile_layer.as_nonserializable(layer_defs).into()
			},
			SerializableLayer::SerializableObjectLayer(_object_layer) => {
				log_err!("Object layers aren't supported yet!");

				Default::default()
			}
		}
	}
}	

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableTileLayer {
	pub name: String,
	pub id: u32,
	pub enabled: bool,
	pub visible: bool,

	pub data: Vec<u32>,
}

impl SerializableTileLayer {
	pub fn as_nonserializable(self, layer_defs: Rc<RefCell<LayerDefinitionCollection>>) -> TileLayer {
		TileLayer { 
			id: self.id,
			layer_defs: layer_defs,
			enabled: self.enabled,
			visible: self.visible,

			data: self.data
		}
	}
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableObjectLayer {
	pub name: String,
	pub id: u32,
	pub data: Vec<SerializableObject>
}