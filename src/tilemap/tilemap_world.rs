use std::{cell::RefCell, rc::Rc};

use iced::{Point, Rectangle, Size};

use crate::{tile_selection::{TileSelection, TileSelectionPoint}, tilemap::{layer_definition::LayerDefinitionCollection, tilemap::Tilemap, tilemap_layer::TilemapLayer}, tilesets::tileset_collection::TilesetCollection, utils::id, widgets::tilemap_canvas::TilemapCanvas};

// TODO: Get rid of serializable classes?
#[derive(Debug, Default, Clone)]
pub struct TilemapWorld {
	pub tilemaps: Vec<Tilemap>,
	pub layer_definitions: Rc<RefCell<LayerDefinitionCollection>>,
	pub tilesets: TilesetCollection,
}

impl TilemapWorld {

	pub fn new(rows: usize, cols: usize, tile_width: usize, tile_height: usize) -> Self {

		let tilemap = Tilemap {
			name: "0".to_string(),
			id: id::bump_id(),
			layers: vec![],
			x: 0,
			y: 0,
			cols: rows,
			rows: cols,
			tile_width: tile_width,
			tile_height: tile_height,
			properties: vec![]
		};

		Self {
			tilemaps: vec![tilemap],
			layer_definitions: Rc::new(RefCell::new(LayerDefinitionCollection::new())),
			tilesets: TilesetCollection::new(),
		}
	}

	// calculates the size of the world
	// tilemap positions can never be negative
	pub fn get_rect(&self) -> Rectangle {
		let mut world_left: i32 = 0;
		let mut world_right: i32 = 0;
		let mut world_bottom: i32 = 0;
		let mut world_top: i32 = 0;

		for tilemap in &self.tilemaps {
			// TODO: make this autodetect tile size
			let right = (tilemap.x + tilemap.cols as i32) * 16;
			let bottom = (tilemap.y + tilemap.rows as i32) * 16;

			if tilemap.x < world_left {
				world_left = tilemap.x;
			}

			if right > world_right {
				world_right = right;
			}

			if tilemap.y < world_top {
				world_top = tilemap.y;
			}

			if bottom > world_bottom {
				world_bottom = bottom;
			}	
		}

		return Rectangle::new(Point::new(world_left as f32, world_top as f32), Size::new((world_right - world_left) as f32, (world_bottom - world_top) as f32));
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
		let width = map.cols;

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
		let width = map.cols;
		let height = map.rows;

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

	pub fn clear_tiles(&mut self, map_id: u32, layer_id: u32, x: usize, y: usize, width: usize, height: usize) {
		let map = self.get_map_mut(map_id);

		if map.is_none() {
			return;
		}

		let map = map.unwrap();
		let cols = map.cols;

		let layer = map.get_layer_mut(layer_id);
		
		if layer.is_none() {
			return;
		}

		let layer = layer.unwrap();

		if let TilemapLayer::TileLayer(tile_layer) = layer {
			for y1 in y..(y + height) {
				for x1 in x..(x + width) {
					let index = y1 * cols + x1;

					tile_layer.set_tile(index, 0);
				}
			}
		}
	}

	// updates layers on all maps based on layer definitions
	pub fn update_layers(&mut self) {

		for map in &mut self.tilemaps {
			map.update_layers(self.layer_definitions.clone());
		}
	}

	pub fn get_map_rects(&self, ignore: Option<u32>) -> Vec<Rectangle> {
		self.tilemaps.iter().filter_map(|map| {
			if ignore.is_some_and(|id| map.id == id) {
				return None;
			}

			Some(map.get_rect())
		}).collect()
	}

	pub fn add_map(&mut self, map: Tilemap) {
		self.tilemaps.push(map);
	}

	pub fn get_tiles(&mut self,
					map_id: u32,
					layer_id: u32,
					x: usize,
					y: usize,
					width: usize,
					height: usize,
					replace: Option<u32>) -> Option<Vec<TileSelectionPoint>> {
		let map_maybe = self.get_map_mut(map_id);

		if let Some(map) = map_maybe {
			return map.get_tiles(layer_id, x, y, width, height, replace);
		}			

		None
	}
}