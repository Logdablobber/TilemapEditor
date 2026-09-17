use std::rc::Rc;

use serde::{ Serialize, Deserialize };
use slint::{ModelRc, ToSharedString, VecModel};
use tiny_skia::Pixmap;

use crate::{TileLayer, serialization::serializable_object::SerializableObject, tilemap::tilemap::{TilemapLayer, TilemapTileLayer}};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum SerializableLayer {
	SerializableTileLayer(SerializableTileLayer),
	SerializableObjectLayer(SerializableObjectLayer),
}

impl SerializableLayer {
	pub fn as_nonserializable(&self) -> TilemapLayer {
		match self {
			SerializableLayer::SerializableTileLayer(tile_layer) => {
				TilemapLayer::TileLayer(tile_layer.as_nonserializable())
			},
			SerializableLayer::SerializableObjectLayer(object_layer) => {
				println!("Object layers aren't supported yet!");

				TilemapLayer::None
			}
		}
	}
}	

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableTileLayer {
	pub name: String,
	pub id: i32,
	pub width: i32,
	pub height: i32,
	pub data: Vec<i32>,
}

impl SerializableTileLayer {
	pub fn as_nonserializable(&self) -> TilemapTileLayer {
		TilemapTileLayer { 
			name: self.name.clone(), 
			id: self.id,
			data: self.data.iter().map(|x| x.clone() as u32).collect(), 
			rows: self.height as usize, 
			cols: self.width as usize, 
			image: None
		}
	}
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableObjectLayer {
	pub name: String,
	pub id: i32,
	pub data: Vec<SerializableObject>
}