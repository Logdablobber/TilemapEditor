use tiny_skia::Pixmap;

#[derive(Debug, Default, Clone)]
pub struct TilemapWorld {
	pub tilemaps: Vec<Tilemap>
}

#[derive(Debug, Default, Clone)]
pub struct Tilemap {
	pub name: String,
	pub layers: Vec<TilemapLayer>,
	pub x: i32,
	pub y: i32,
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
	pub id: i32,
	pub data: Vec<u32>,
	pub rows: usize,
	pub cols: usize,
	pub image: Option<Pixmap>
}