use serde::{ Serialize, Deserialize };
use crate::serialization::{serializable_tilemap::SerializableTilemap, serializable_tileset::SerializableTileset};

#[derive(Serialize, Deserialize)]
pub struct SerializableWorld {
	pub tilesets: Vec<SerializableTileset>,
	pub tilemaps: Vec<SerializableTilemap>,
}