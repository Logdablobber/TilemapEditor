use iced::{Color, Font, theme::Palette};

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

pub const TEAL: Color = Color::from_rgb8(0, 128, 128);
pub const BLUE: Color = Color::from_rgb8(0, 0, 128);
pub const BLACK: Color = Color::from_rgb8(0, 0, 0);
pub const WHITE: Color = Color::from_rgb8(255, 255, 255);
pub const GRAY: Color = Color::from_rgb8(192, 192, 192);
pub const DARK_GRAY: Color = Color::from_rgb8(127, 127, 127);
pub const LIGHT_GRAY: Color = Color::from_rgb8(223, 223, 223);

pub const PIXEL_SIZE: f32 = 2.0;

pub static PALETTE: Palette = Palette {
    background: GRAY, 
    text: BLACK,
    primary: LIGHT_GRAY, // header color
    success: TEAL, // teal/lighter blue
    warning: DARK_GRAY, // dark gray
    danger: BLUE, // light gray
};

pub const FONT: Font = Font::with_name("W95FA");