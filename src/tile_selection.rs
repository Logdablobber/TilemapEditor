#[derive(Default, Debug, Clone)]
pub struct TileSelection {
	
	pub selected_tiles: Vec<u32>,
	pub selection_width: usize,
	pub selection_height: usize,
}