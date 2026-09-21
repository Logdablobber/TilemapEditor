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

	pub fn get_tileset_by_id(&self, id: u32) -> Option<&Tileset> {
	
		self.tilesets.iter().find(|x| x.id == id)
	}

	pub fn get_tileset_name_by_id(&self, id: u32) -> Option<String> {
		self.tilesets.iter().find(|x| x.id == id).map(|x| x.text.clone())
	}	

	pub fn get_tileset_by_name(&self, name: String) -> Option<&Tileset> {
		self.tilesets.iter().find(|x| x.text == name)
	}

	// TODO: add support for flags
	pub fn get_tile(&self, index: u32) -> Result<Pixmap, &'static str> {
		let tileset_data = self.get_index_first_guid(index);

		if tileset_data.is_none() {
			return Err("index out of range");
		}

		let (i, first_guid) = tileset_data.unwrap();

		if i == -1 {
			return Ok(self.empty_tileset.source.as_ref().unwrap().clone());
		}

		let tileset = &self.tilesets[i as usize];

		return tileset.get_tile(index - first_guid)
	}

	pub fn get_tilesets(&self) -> Vec<&Tileset> {
	
		return self.tilesets.iter().collect();
	}

	pub fn get_tileset_names(&self) -> Vec<String> {
		return self.tilesets.iter().map(|x| x.text.clone()).collect();
	}

	pub fn get_width(&self) -> u32 {
		return self.tilesets[0].tile_width;
	}

	pub fn get_height(&self) -> u32 {
		return self.tilesets[0].tile_height;
	}
}