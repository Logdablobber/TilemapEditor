use std::cell::RefCell;

use crate::{ClippedImage, primatives::point::Point};
use slint::{Image};

pub struct TilesetAtlas {
	pub source: RefCell<Image>,
	pub tile_width: u32,
	pub tile_height: u32,

	pub rows: u32,
	pub cols: u32,
}

impl TilesetAtlas {
	pub fn new(source: Image, tile_width: u32, tile_height: u32) -> Self {
		let rows = source.size().height / tile_height;
		let cols = source.size().width / tile_width;

		let source = RefCell::new(source);

		Self {
			source,
			tile_width,
			tile_height,
			rows,
			cols,
		}
	}

	pub fn get_pos(&self, tile_id: u32) -> Option<Point> {
		let x = tile_id % self.cols;
		let y = tile_id / self.cols;

		if y > self.rows {
			return None;
		}

		Some(Point::new(x as i32, y as i32))
	}

	pub fn get_tile(&self, tile_id: u32) -> Option<ClippedImage> {
		let pos = self.get_pos(tile_id).expect("Index out of range");

		let tile_image = self.source.clone().into_inner();

		Some(ClippedImage {
			source: tile_image, 
			clipX: pos.x, 
			clipY: pos.y, 
			clipWidth: self.tile_width as i32, 
			clipHeight: self.tile_height as i32})
	}

	pub fn get_all_tiles(&self) -> Vec<ClippedImage> {
		let mut tiles: Vec<ClippedImage> = vec![];

		for x in 0..self.cols {
			for y in 0..self.rows {
				tiles.push(ClippedImage {
					source: self.source.clone().into_inner(),
					clipX: (x * self.tile_width) as i32,
					clipY: (y * self.tile_height) as i32,
					clipWidth: self.tile_width as i32,
					clipHeight: self.tile_width as i32,
				});
			}
		}

		tiles
	}
}