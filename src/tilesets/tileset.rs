use std::rc::Rc;

use include_assets::NamedArchive;
use slint::{Image, Model, ModelRc, ToSharedString, VecModel};

use crate::{TileSet, utils::image_loader::ImageLoader};

impl TileSet {
	pub fn new(archive: Rc<NamedArchive>, source: &str, tile_width: u32, tile_height: u32) -> Self {
		let image = ImageLoader::load(archive, source).expect("Failed to load image");

		let cols = image.size().width / tile_width;
		let rows = image.size().height / tile_height;

		Self {
			text: source.into(),
			Columns: cols as i32,
			Rows: rows as i32,
			Source: image,
			SourceFile: source.into(),
			TileHeight: tile_height as i32,
			TileWidth: tile_width as i32,
			FirstGUID: 1 // this will get set in TileSetCollection
		}
	}

	pub fn from_image(source: Image, tile_width: u32, tile_height: u32) -> Self {

		let cols = source.size().width / tile_width;
		let rows = source.size().height / tile_height;

		Self {
			text: "N/A".to_shared_string(),
			Columns: cols as i32,
			Rows: rows as i32,
			Source: source,
			SourceFile: "N/A".to_shared_string(),
			TileHeight: tile_height as i32,
			TileWidth: tile_width as i32,
			FirstGUID: 1 // this will get set in TileSetCollection
		}
	}

	pub fn count(&self) -> usize {
		(self.Columns * self.Rows) as usize
	}
}