use std::rc::Rc;

use include_assets::NamedArchive;
use serde::{ Serialize, Deserialize };

use crate::TileSet;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableTileset {
	pub path: String,
	pub first_guid: i32,
	pub tile_width: i32,
	pub tile_height: i32,
}

impl SerializableTileset {
	pub fn to_nonserializable(&self, archive: Rc<NamedArchive>) -> TileSet {
		TileSet::new(archive, self.path.as_str(), self.tile_width as u32, self.tile_height as u32)
	}
}