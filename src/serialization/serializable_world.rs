use serde::{ Serialize, Deserialize };
use crate::{serialization::{serializable_tilemap::SerializableTilemap, serializable_tileset::SerializableTileset}, tilemap::tilemap::TilemapWorld};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableWorld {
	pub tilesets: Vec<SerializableTileset>,
	pub tilemaps: Vec<SerializableTilemap>,
}

impl SerializableWorld {
	pub fn as_nonserializable(&self) -> TilemapWorld {
		return TilemapWorld { tilemaps: self.tilemaps.iter().map(|x| x.as_nonserializable()).collect() }
	}
}