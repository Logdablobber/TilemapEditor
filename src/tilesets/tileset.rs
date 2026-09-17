use std::rc::Rc;
use include_assets::NamedArchive;
use tiny_skia::Pixmap;

use crate::{utils::image_loader::ImageLoader};

#[derive(Debug, Default, Clone)]
pub struct Tileset {
	pub text: String,
	pub cols: u32,
	pub rows: u32,
	pub source: Option<Pixmap>,
	source_file: String,
	pub tile_height: u32,
	pub tile_width: u32,
	pub first_guid: usize
}

impl Tileset {
	pub fn new(archive: Rc<NamedArchive>, source: &str, tile_width: u32, tile_height: u32) -> Self {
		let image = ImageLoader::load(archive, source).expect("Failed to load image, make sure it's a png");

		let cols = image.width() / tile_width;
		let rows = image.height() / tile_height;

		Self {
			text: source.into(),
			cols: cols,
			rows: rows,
			source: Some(image),
			source_file: source.into(),
			tile_height: tile_height,
			tile_width: tile_width,
			first_guid: 1 // this will get set in TileSetCollection
		}
	}

	pub fn from_image(source: Pixmap, tile_width: u32, tile_height: u32) -> Self {

		let cols = source.width() / tile_width;
		let rows = source.height() / tile_height;

		Self {
			text: "N/A".into(),
			cols: cols,
			rows: rows,
			source: Some(source),
			source_file: "N/A".into(),
			tile_height: tile_height,
			tile_width: tile_width,
			first_guid: 1 // this will get set in TileSetCollection
		}
	}

	pub fn count(&self) -> usize {
		(self.cols * self.rows) as usize
	}
}