use std::rc::Rc;
use include_assets::NamedArchive;
use tiny_skia::Pixmap;

use crate::{utils::image_loader::ImageLoader};

static mut NEXT_ID: u32 = 0;

fn bump_id() -> u32 {
	unsafe {
		let res = NEXT_ID;

		NEXT_ID += 1;

		return res;
	}
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Tileset {
	pub text: String,
	pub id: u32,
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
			id: bump_id(),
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
			id: bump_id(), 
			cols: cols,
			rows: rows,
			source: Some(source),
			source_file: "N/A".into(),
			tile_height: tile_height,
			tile_width: tile_width,
			first_guid: 1 // this will get set in TileSetCollection
		}
	}

	pub fn get_tile(&self, index: u32) -> Result<Pixmap, &'static str> {
	
		let x = (index % self.cols) * self.tile_width;
		let y = (index / self.cols) * self.tile_height;

		let rect = tiny_skia::IntRect::from_xywh(x as i32, y as i32, self.tile_width, self.tile_height).unwrap();

		self.source.as_ref().unwrap().clone_rect(rect).ok_or("Failed to clip rect")
	}

	pub fn count(&self) -> usize {
		(self.cols * self.rows) as usize
	}
}

impl std::fmt::Display for Tileset {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str(&self.text)
	}
}