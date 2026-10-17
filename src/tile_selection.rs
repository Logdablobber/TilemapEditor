use iced::Rectangle;

#[derive(Default, Clone)]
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

impl std::fmt::Debug for TileSelection {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("TileSelection").field("selected_tiles", &self.selected_tiles).field("random_enabled", &self.random_enabled).field("random_index", &self.random_index).field("selection_enabled", &self.selection_enabled).field("selection_start_x", &self.selection_start_x).field("selection_start_y", &self.selection_start_y).field("selection_width", &self.selection_width).field("selection_height", &self.selection_height).finish()
	}
}

impl TileSelection {

	pub fn get_selection_rect(&self) -> Option<Rectangle<usize>> {
		if let Some(x) = self.selection_start_x &&
			let Some(y) = self.selection_start_y &&
			let Some(width) = self.selection_width &&
			let Some(height) = self.selection_height {

			return Some(Rectangle {x: x, y: y, width: width, height: height});
		}

		None
	}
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