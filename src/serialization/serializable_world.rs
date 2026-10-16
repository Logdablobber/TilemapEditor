use std::{cell::RefCell, rc::Rc, sync::Arc};

use iced::Task;
use include_assets::NamedArchive;
use serde::{ Serialize, Deserialize };
use crate::{Message, serialization::serializable_tilemap::SerializableTilemap, tilemap::{layer_definition::LayerDefinitionCollection, tilemap_world::TilemapWorld}, tilesets::{tileset::TilesetData, tileset_collection::TilesetCollection}};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableWorld {
	pub tilesets: Vec<TilesetData>,
	pub tilemaps: Vec<SerializableTilemap>,
	pub layer_definitions: LayerDefinitionCollection,
}

impl SerializableWorld {
	pub fn as_nonserializable(self) -> (TilemapWorld, Task<Message>) {
		let layer_defs = Rc::new(RefCell::new(self.layer_definitions));

		let mut tilesets = TilesetCollection::new();
		let inits = tilesets.set_tilesets(self.tilesets);

		return (TilemapWorld { 
			tilemaps: self.tilemaps.into_iter().map(|x| x.as_nonserializable(layer_defs.clone())).collect(),
			tilesets: tilesets,
			layer_definitions: layer_defs,
		}, inits)
	}
}