use std::rc::Rc;

use include_assets::NamedArchive;
use serde::{ Serialize, Deserialize };
use crate::{serialization::{serializable_tilemap::SerializableTilemap, serializable_tileset::SerializableTileset}, tilemap::tilemap::TilemapWorld, tilesets::tileset_collection::TilesetCollection};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableWorld {
	pub tilesets: Vec<SerializableTileset>,
	pub tilemaps: Vec<SerializableTilemap>,
}

impl SerializableWorld {
	pub fn as_nonserializable(&self, archive: Rc<NamedArchive>) -> TilemapWorld {
		return TilemapWorld { 
			tilemaps: self.tilemaps.iter().map(|x| x.as_nonserializable()).collect(),
			tilesets: TilesetCollection::new(self.tilesets.iter().map(|x| x.as_nonserializable(archive.clone())).collect()),
		}
	}
}