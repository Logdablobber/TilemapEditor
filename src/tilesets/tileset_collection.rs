use std::rc::Rc;

use slint::{Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, ToSharedString, VecModel};

use crate::{ClippedImage, TileData, TileSet, TileSetCollection};

impl TileSetCollection {

	pub fn new(mut tilesets: Vec<TileSet>) -> Self {
		
		let empty_buffer = SharedPixelBuffer::<Rgba8Pixel>::new(16, 16);
		let empty_image = Image::from_rgba8(empty_buffer);
		
		let mut index: i32 = 0;
		for tileset in &mut tilesets {
			tileset.FirstGUID = index;

			index += tileset.count() as i32;
		}

		let tilesets = ModelRc::from(Rc::new(VecModel::from(tilesets)));

		Self {
			tilesets: tilesets,
			empty_image: empty_image.clone(),
			empty_tileset: TileSet::from_image(empty_image, 16, 16),
		}
	}

	pub fn get_tile(&self, tile_id: i32) -> Result<TileData, &'static str> {
		if tile_id == 0 {
			return Ok(TileData { 
			image: ClippedImage{
				source: self.empty_image.clone(),
				clipX: 0,
				clipY: 0,
				clipHeight: 16,
				clipWidth: 16,
			}, 
			tileId: 0});
		}

		for i in 0..self.tilesets.row_count() {
			let tileset = self.tilesets.row_data(i).expect("Tileset doesn't exist...");

			if tileset.FirstGUID + (tileset.count() as i32) <= tile_id {
				continue;
			}

			return Ok(tileset.Tiles.row_data((tile_id - tileset.FirstGUID) as usize).expect(format!("Tile didn't exist (id: {})", tile_id).as_str()));
		}

		Err("Failed to find tile")
	}

	// returns the index of the tileset containing the tile_id
	// and the first guid of that tileset
	pub fn get_index_first_guid(&self, tile_id: i32) -> Option<(i32, i32)> {
		if tile_id == 0 {
			return Some((-1, 0));
		}

		for i in 0..self.tilesets.row_count() {
			let tileset = self.tilesets.row_data(i).expect("Tileset doesn't exist...");

			if tileset.FirstGUID + (tileset.count() as i32) <= tile_id {
				continue;
			}

			return Some((i as i32, tileset.FirstGUID));
		}

		return None;
	}

	pub fn get_tileset(&self, index: i32) -> Result<TileSet, &'static str> {
		if index >= (self.tilesets.row_count() as i32) {
			return Err("Index out of range");
		}

		if index == -1 {
			return Ok(self.empty_tileset.clone());
		}

		return Ok(self.tilesets.row_data(index as usize).expect("Tileset doesn't exist"));
	}

	pub fn get_width(&self) -> i32 {
		return self.tilesets.row_data(0).unwrap().TileWidth;
	}

	pub fn get_height(&self) -> i32 {
		return self.tilesets.row_data(0).unwrap().TileHeight;
	}
}