use std::rc::Rc;

use slint::{ModelRc, VecModel};

use include_assets::{NamedArchive, include_dir};

use crate::utils::funcs::Funcs;
use crate::utils::image_loader::ImageLoader;

mod tilesets;
mod utils;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
	let archive = Rc::new(NamedArchive::load(include_dir!("./src/Assets/")));

    let main_window = Rc::new(MainWindow::new()?);

	Funcs::init(main_window.clone());

	let tile_ids = Rc::new(VecModel::from(
		vec![42, 42, 42, 
			42, 42, 42, 
			42, 42, 42]));

	main_window.set_size(64.0);
	main_window.set_cols(3);
	main_window.set_tileIds(ModelRc::from(tile_ids.clone()));

	let main_window_weak = main_window.as_weak();

	main_window.on_get_tile_data(move |tile_id| {
		let tilesets = main_window_weak.unwrap().get_tilesets();

		return tilesets.get_tile(tile_id).expect("Tile doesn't exist");
	});

	let empty_image = ImageLoader::load(archive.clone(), "empty-image.png").expect("Failed to load empty image");

	let tileset = TileSet::new(archive.clone(), "Tileset.png", 16, 16);
	let obj_tileset = TileSet::new(archive.clone(), "Objects.png", 16, 16);

	let tileset_collection = TileSetCollection::new(empty_image, vec![tileset, obj_tileset]);

	main_window.set_selector_tileset(tileset_collection.get_tileset(0).expect(""));
	main_window.set_tilesets(tileset_collection);

    main_window.run()
}