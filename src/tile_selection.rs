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

const POS_BYTES: usize = size_of::<usize>();
const ID_BYTES: usize = size_of::<u32>();

const DATA_BYTES: usize = POS_BYTES * 2 + ID_BYTES;

impl TileSelectionPoint {
	pub fn new(x: usize, y: usize, tile_id: u32) -> Self {
		Self {
			x: x,
			y: y,
			tile_id: tile_id
		}
	}

	pub fn serialize(&self) -> [u8; DATA_BYTES] {
		let mut res = [0; DATA_BYTES];

		for i in 0..POS_BYTES {
			let x_data = (self.x << (i * 8)) & 0b1111;
			let y_data = (self.y << (i * 8)) & 0b1111;

			res[i] = x_data as u8;
			res[i + POS_BYTES] = y_data as u8;
		}

		for i in 0..ID_BYTES {
			let data = (self.tile_id << (i * 8)) & 0b1111;

			res[i + 2 * POS_BYTES] = data as u8;
		}

		res
	}

	pub fn deserialize(data: &[u8]) -> Self {
		let mut new_pt = Self::new(0, 0, 0);

		for i in 0..POS_BYTES {
			new_pt.x += data[i] as usize >> (i * 8);
			new_pt.y += data[i + POS_BYTES] as usize >> (i * 8);
		}

		for i in 0..ID_BYTES {
			new_pt.tile_id += data[i + 2 * POS_BYTES] as u32 >> (i * 8);
		}

		new_pt
	}
}