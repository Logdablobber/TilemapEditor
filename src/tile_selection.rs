
#[derive(Default, Debug, Clone)]
pub struct TileSelection {
	
	pub selected_tiles: Vec<TileSelectionPoint>,
	pub random_enabled: bool,
	pub random_index: usize,
	// this is for drag selecting
	pub selection_enabled: bool,
	pub selection_start_x: Option<usize>,
	pub selection_start_y: Option<usize>,
	pub selection_width: Option<usize>,
	pub selection_height: Option<usize>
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