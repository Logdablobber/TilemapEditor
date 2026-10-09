use std::{cell::RefCell, rc::Rc, sync::Arc};

use include_assets::NamedArchive;
use serde::{ Serialize, Deserialize };
use crate::{serialization::serializable_tilemap::SerializableTilemap, tilemap::{layer_definition::LayerDefinitionCollection, tilemap_world::TilemapWorld}, tilesets::{tileset::TilesetData, tileset_collection::TilesetCollection}};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableWorld {
	pub tilesets: Vec<TilesetData>,
	pub tilemaps: Vec<SerializableTilemap>,
	pub layer_definitions: LayerDefinitionCollection,
	pub tile_width: usize,
	pub tile_height: usize,
}

impl SerializableWorld {
	pub fn as_nonserializable(self) -> TilemapWorld {
		let layer_defs = Rc::new(RefCell::new(self.layer_definitions));

		return TilemapWorld { 
			tilemaps: self.tilemaps.into_iter().map(|x| x.as_nonserializable(layer_defs.clone())).collect(),
			tilesets: TilesetCollection::new(self.tilesets.iter().map(|x| x.into()).collect()),
			layer_definitions: layer_defs,
			tile_width: self.tile_width,
			tile_height: self.tile_height
		}
	}
}