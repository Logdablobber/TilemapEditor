use tiny_skia::Pixmap;

use crate::tilesets::tileset::Tileset;

#[derive(Debug, Default, Clone)]
pub struct TilesetCollection {
	tilesets: Vec<Tileset>,
	empty_tileset: Tileset
}

impl TilesetCollection {

	pub fn new(mut tilesets: Vec<Tileset>) -> Self {
		
		let empty_image = Pixmap::new(16, 16).unwrap();
		
		let mut index: usize = 0;
		for tileset in &mut tilesets {
			tileset.first_guid = index;

			index += tileset.count();
		}

		Self {
			tilesets: tilesets,
			empty_tileset: Tileset::from_image(empty_image, 16, 16),
		}
	}

	// returns the index of the tileset containing the tile_id
	// and the first guid of that tileset
	pub fn get_index_first_guid(&self, tile_id: u32) -> Option<(i32, u32)> {
		if tile_id == 0 {
			return Some((-1, 0));
		}

		for i in 0..self.tilesets.len() {
			let tileset = &self.tilesets[i];

			if tileset.first_guid + tileset.count() <= tile_id as usize {
				continue;
			}

			return Some((i as i32, tileset.first_guid as u32));
		}

		return None;
	}

	pub fn get_tileset(&self, index: i32) -> Result<&Tileset, &'static str> {
		if index >= (self.tilesets.len() as i32) {
			return Err("Index out of range");
		}

		if index == -1 {
			return Ok(&self.empty_tileset);
		}

		return Ok(&self.tilesets[index as usize]);
	}

	pub fn get_width(&self) -> u32 {
		return self.tilesets[0].tile_width;
	}

	pub fn get_height(&self) -> u32 {
		return self.tilesets[0].tile_height;
	}
}