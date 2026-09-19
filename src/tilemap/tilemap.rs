use iced::Size;
use tiny_skia::Pixmap;

use crate::{tile_selection::TileSelection, tilesets::tileset_collection::TilesetCollection, utils::funcs::Funcs};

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

	pub fn set_tile(&mut self, map_id: u32, layer_id: u32, x: u32, y: u32, tile_id: u32) {
	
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
		
			tile_layer.set_tile((y as usize) * width + (x as usize), tile_id);
		}
	}

	pub fn set_tiles(&mut self, map_id: u32, layer_id: u32, x: u32, y: u32, tiles: &TileSelection) {
	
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
		
			for i in 0..tiles.selection_height {
				for j in 0..tiles.selection_height {
					let layer_index = ((y as usize) + i) * width + (x as usize) + j;
					let tile_index = i * tiles.selection_width + j;

					tile_layer.set_tile(layer_index, tiles.selected_tiles[tile_index]);
				}
			} 
			
		}
	}
}

#[derive(Debug, Default, Clone)]
pub struct Tilemap {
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

	pub fn get_width(&self) -> usize {
		return self.width;
	}
}

#[derive(Debug, Default, Clone)]
pub enum TilemapLayer {
	#[default]
	None,
	TileLayer(TilemapTileLayer)
}

#[derive(Debug, Clone)]
pub struct TilemapTileLayer {
	pub name: String,
	pub id: u32,
	pub data: Vec<u32>,
}

impl TilemapTileLayer {
	pub fn set_tile(&mut self, index: usize, tile_id: u32) {
	
		self.data[index] = tile_id;
	}
}