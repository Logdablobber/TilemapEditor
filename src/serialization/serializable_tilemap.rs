use serde::{ Serialize, Deserialize };

use crate::{serialization::serializable_layer::SerializableLayer, tilemap::tilemap::Tilemap};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableTilemap {
	pub name: String,
	pub id: i32,
	pub layers: Vec<SerializableLayer>,
	pub x: i32,
	pub y: i32,
	pub width: i32,
	pub height: i32,
	pub tile_width: i32,
	pub tile_height: i32
}

impl SerializableTilemap {
	pub fn as_nonserializable(&self) -> Tilemap {
	
		Tilemap { 
			name: self.name.clone(), 
			id: self.id as u32,
			layers: self.layers.iter().map(|x| x.as_nonserializable()).collect(), 
			x: self.x as u32, 
			y: self.y as u32,
			width: self.width as usize,
			height: self.height as usize,
			tile_height: self.tile_height as usize,
			tile_width: self.tile_width as usize,
		}
	}
}