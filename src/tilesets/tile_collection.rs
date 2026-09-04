use std::collections::HashMap;

use slint::Image;

use crate::primatives::point::Point;

// this is to simplify rendering
// by batching images based on tileset
pub struct TileCollection {
	pub image: Image,
	pub tile_width: u32,
	pub tile_height: u32,
	pub columns: u32,
	pub rows: u32,
	pub tiles: HashMap<u32, Vec<Point>>,
}