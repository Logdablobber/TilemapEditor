use std::{cell::RefCell, rc::Rc};

use iced::Size;

use crate::{tile_selection::TileSelection, tilemap::{layer_definition::LayerDefinitionCollection, tilemap::Tilemap, tilemap_layer::TilemapLayer}, tilesets::tileset_collection::TilesetCollection, widgets::tilemap_canvas::TilemapCanvas};

static mut MAP_ID: u32 = 0;

// TODO: Get rid of serializable classes?
#[derive(Debug, Default, Clone)]
pub struct TilemapWorld {
	pub tilemaps: Vec<Tilemap>,
	pub layer_definitions: Rc<RefCell<LayerDefinitionCollection>>,
	pub tilesets: TilesetCollection,
	pub tile_width: usize,
	pub tile_height: usize,
}

impl TilemapWorld {

	pub fn new(rows: usize, cols: usize, tile_width: usize, tile_height: usize) -> Self {
		let id;

		unsafe {
			id = MAP_ID;
			MAP_ID += 1;
		}

		let tilemap = Tilemap {
			name: "0".to_string(),
			id: id,
			layers: vec![],
			x: 0,
			y: 0,
			width: rows,
			height: cols,
		};

		Self {
			tilemaps: vec![tilemap],
			layer_definitions: Rc::new(RefCell::new(LayerDefinitionCollection::new())),
			tilesets: TilesetCollection::new(vec![]),
			tile_width: tile_width,
			tile_height: tile_height
		}
	}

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

	// updates layers on all maps based on layer definitions
	pub fn update_layers(&mut self) {

		for map in &mut self.tilemaps {
			map.update_layers(self.layer_definitions.clone());
		}
	}
}