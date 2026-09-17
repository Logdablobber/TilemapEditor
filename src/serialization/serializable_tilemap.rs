use serde::{ Serialize, Deserialize };

use crate::{serialization::serializable_layer::SerializableLayer, tilemap::tilemap::Tilemap};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableTilemap {
	pub name: String,
	pub layers: Vec<SerializableLayer>,
	pub x: i32,
	pub y: i32,
}

impl SerializableTilemap {
	pub fn as_nonserializable(&self) -> Tilemap {
	
		Tilemap { 
			name: self.name.clone(), 
			layers: self.layers.iter().map(|x| x.as_nonserializable()).collect(), 
			x: self.x, 
			y: self.y 
		}
	}
}