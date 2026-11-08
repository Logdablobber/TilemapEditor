pub static SCROLL_SPEED: f32 = 0.03;
pub const MIN_ZOOM: f32 = 0.3;
pub const MAX_ZOOM: f32 = 25.0;
pub const ZOOM_THRESHOLD: f32 = 1.5; // threshold for toggling map & world editing modes

pub const RESIZE_NODE_RADIUS: f32 = 3.0;
pub const RESIZE_NODE_OFFSET: f32 = 1.5;

pub const DEFAULT_MAP_ROWS: usize = 10;
pub const DEFAULT_MAP_COLS: usize = 10;
pub const DEFAULT_TILE_WIDTH: usize = 16;
pub const DEFAULT_TILE_HEIGHT: usize = 16;

pub const DEFAULT_MAP_WIDTH: usize = 160;
pub const DEFAULT_MAP_HEIGHT: usize = 160;

pub const TILESET_FILE_FORMATS: &[&str] = &["png", "jpeg", "webp"];

#[allow(dead_code)]
pub static MAP_BLANK_TO_ERASE: bool = true; // TODO: Implement this
