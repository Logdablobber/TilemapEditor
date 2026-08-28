use std::{path::{self, Path}, rc::Rc};

use slint::{Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};

use include_assets::{NamedArchive, include_dir};

use crate::tilesets::tileset_atlas::TilesetAtlas;

mod tilesets;
mod primatives;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
	let archive = NamedArchive::load(include_dir!("./src/Assets/"));
	let tileset_image_data = archive.get("Tileset.png").unwrap();

    let main_window = MainWindow::new()?;

	main_window.set_size(64.0);

	let tileset_image = image::load_from_memory(tileset_image_data).expect("Error loading tileset").into_rgba8();

	let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
		tileset_image.as_raw(),
		tileset_image.width(),
		tileset_image.height(),
	);

	let atlas = TilesetAtlas::new(Image::from_rgba8(buffer), 16, 16);

	let tiles = TileData::from(atlas.get_all_tiles());

	let tile_model = ModelRc::from(Rc::new(VecModel::from(tiles)));

	main_window.set_Tileset(tile_model);

    main_window.run()
}