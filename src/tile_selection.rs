use iced::Point;

#[derive(Default, Debug, Clone)]
pub struct TileSelection {
	
	pub selected_tiles: Vec<TileSelectionPoint>,
	pub random_enabled: bool,
	pub random_index: usize,
}

#[derive(Default, Debug, Clone)]
pub struct TileSelectionPoint {
	pub x: usize,
	pub y: usize,
	pub tile_id: u32,
}

impl TileSelectionPoint {
	pub fn new(x: usize, y: usize, tile_id: u32) -> Self {
		Self {
			x: x,
			y: y,
			tile_id: tile_id
		}
	}
}