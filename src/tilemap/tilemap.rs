use iced::Size;

use crate::{tile_selection::TileSelection, tilesets::tileset_collection::TilesetCollection, widgets::tilemap_canvas::TilemapCanvas};

// TODO: Get rid of serializable classes?
#[derive(Debug, Default, Clone)]
pub struct TilemapWorld {
	pub tilemaps: Vec<Tilemap>,
	pub tilesets: TilesetCollection
}

impl TilemapWorld {

	// calculates the size of the world
	// tilemap positions can never be negative
	pub fn get_size(&self) -> Size {
		let mut width: usize = 0;
		let mut height: usize = 0;

		for tilemap in &self.tilemaps {
			// TODO: make this autodetect tile size
			let right = (tilemap.x as usize + tilemap.width) * 16;
			let bottom = (tilemap.x as usize + tilemap.width) * 16;

			if right > width {
				width = right;
			}

			if bottom > height {
				height = bottom;
			}	
		}

		return Size::new(width as f32, height as f32)
	}

	// TODO: Make this faster?
	pub fn get_map(&self, id: u32) -> Option<&Tilemap> {
		self.tilemaps.iter().find(|x| x.id == id)
	}

	pub fn get_map_mut(&mut self, id: u32) -> Option<&mut Tilemap> {
		self.tilemaps.iter_mut().find(|x| x.id == id)
	}

	pub fn set_tile(&mut self, map_id: u32, layer_id: u32, x: usize, y: usize, tile_id: u32) {
	
		let map = self.get_map_mut(map_id);

		if map.is_none() {
			return;
		}

		let map = map.unwrap();
		let width = map.width;

		let layer = map.get_layer_mut(layer_id);
		
		if layer.is_none() {
			return;
		}

		let layer = layer.unwrap();

		if let TilemapLayer::TileLayer(tile_layer) = layer {
		
			tile_layer.set_tile(y * width + x, tile_id);
		}
	}

	pub fn set_tiles(&mut self, map_id: u32, layer_id: u32, x: usize, y: usize, tiles: &TileSelection) {
	
		let map = self.get_map_mut(map_id);

		if map.is_none() {
			return;
		}

		let map = map.unwrap();
		let width = map.width;
		let height = map.height;

		let layer = map.get_layer_mut(layer_id);
		
		if layer.is_none() {
			return;
		}

		let layer = layer.unwrap();

		if let TilemapLayer::TileLayer(tile_layer) = layer {
			for tile in &tiles.selected_tiles {
				let x1 = tile.x + x;
				let y1 = tile.y + y;

				if x1 >= width || y1 >= height {
					continue;
				}

				if !TilemapCanvas::is_in_selection(x1, y1, tiles) { continue; }

				let index = y1 * width + x1;
				
				tile_layer.set_tile(index, tile.tile_id);
			}
		}
	}

	pub fn reorder_tilesets(&mut self, order: Vec<usize>) {
		let old_first_guids = self.tilesets.get_first_guids();

		let new_first_guids = self.tilesets.reorder_tilesets(order);

		if let Some(new_first_guids) = new_first_guids {

			for tilemap in &mut self.tilemaps {
				tilemap.update_tile_ids(&old_first_guids, &new_first_guids);
			}
		}
	}
}

#[derive(Debug, Default, Clone)]
pub struct Tilemap {
	#[allow(dead_code)]
	pub name: String,
	pub id: u32,
	pub layers: Vec<TilemapLayer>,
	pub x: u32,
	pub y: u32,
	pub width: usize,
	pub height: usize,
	pub tile_width: usize,
	pub tile_height: usize
}

impl Tilemap {
	pub fn get_layer(&self, id: u32) -> Option<&TilemapLayer> {
		self.layers.iter().find(|x| {
		
			if let TilemapLayer::TileLayer(tile_layer) = x  {
				return tile_layer.id == id;
			}

			// TODO: Implement object layers
			return false;
		})
	}

	pub fn get_layer_mut(&mut self, id: u32) -> Option<&mut TilemapLayer> {
		self.layers.iter_mut().find(|x| {
		
			if let TilemapLayer::TileLayer(tile_layer) = x  {
				return tile_layer.id == id;
			}

			// TODO: Implement object layers
			return false;
		})
	}

	pub fn update_tile_ids(&mut self, old_first_guids: &Vec<u32>, new_first_guids: &Vec<u32>) {

		for layer in &mut self.layers {
			layer.update_tile_ids(old_first_guids, new_first_guids);
		}
	}
}

#[derive(Debug, Default, Clone)]
pub enum TilemapLayer {
	#[default]
	None,
	TileLayer(TilemapTileLayer)
}

impl TilemapLayer {
	pub fn get_name(&self) -> String {
		if let TilemapLayer::TileLayer(tile_layer) = &self {
		
			return tile_layer.name.clone();
		}

		return "".to_string();
	}

	pub fn set_name(&mut self, name: String) {
		if let TilemapLayer::TileLayer(tile_layer) = &mut *self {
		
			tile_layer.set_name(name);
		}
	}

	pub fn get_id(&self) -> u32 {
		if let TilemapLayer::TileLayer(tile_layer) = &self {
		
			return tile_layer.id;
		}

		return 0;
	}

	pub fn is_tile_layer(&self) -> bool {
		if let TilemapLayer::TileLayer(_) = &self {
			return true;
		}

		return false;
	}

	pub fn get_enabled(&self) -> bool {
		if let TilemapLayer::TileLayer(tile_layer) = &self {
		
			return tile_layer.enabled;
		}

		return false;
	}

	pub fn set_enabled(&mut self, value: bool) {
		if let TilemapLayer::TileLayer(tile_layer) = &mut *self {
		
			tile_layer.enabled = value;
		}
	}

	#[allow(dead_code)]
	pub fn get_visible(&self) -> bool {
		if let TilemapLayer::TileLayer(tile_layer) = &self {
		
			return tile_layer.visible;
		}

		return false;
	}

	pub fn update_tile_ids(&mut self, old_first_guids: &Vec<u32>, new_first_guids: &Vec<u32>) {
		if let TilemapLayer::TileLayer(tile_layer) = &mut *self {

			let tileset_len = old_first_guids.len();
		
			for i in 0..tile_layer.data.len() {

				let guid = tile_layer.data[i];

				for j in 0..tileset_len {
					let first_guid = old_first_guids[j];

					if guid < first_guid {
						continue;
					}

					if j == tileset_len - 1 || 
						guid < old_first_guids[j + 1] {
						
						tile_layer.data[i] = guid - old_first_guids[j] + new_first_guids[j];
						break;
					}
				} 
			}
		}
	}
}

#[derive(Debug, Clone)]
pub struct TilemapTileLayer {
	pub name: String,
	pub id: u32,
	pub enabled: bool,
	#[allow(dead_code)]
	pub visible: bool,
	pub data: Vec<u32>,
}

impl TilemapTileLayer {
	pub fn set_tile(&mut self, index: usize, tile_id: u32) {
	
		self.data[index] = tile_id;
	}

	pub fn set_name(&mut self, name: String) {
		self.name = name;
	}
}