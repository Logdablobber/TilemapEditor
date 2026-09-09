use core::arch;
use std::fs::File;
use std::io::Write;
use std::rc::Rc;

use slint::{ComponentHandle, Image, ModelRc, ToSharedString, VecModel};

use include_assets::{NamedArchive, include_dir};

use crate::serialization::serializable_layer::SerializableLayer::{self, SerializableObjectLayer, SerializableTileLayer};
use crate::serialization::serializable_world::SerializableWorld;
use crate::serialization::tilemap_serializer::TilemapSerializer;
use crate::utils::funcs::Funcs;
use crate::utils::image_loader::ImageLoader;

mod tilesets;
mod utils;
mod serialization;
mod primatives;
mod states;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
	let archive = Rc::new(NamedArchive::load(include_dir!("./src/Assets/")));

    let main_window = Rc::new(MainWindow::new()?);

	Funcs::init(main_window.clone(), archive.clone());

	create_tilemap(main_window.clone(), 10, 10, 3);
	main_window.set_size(64.0);

	let empty_image = ImageLoader::load(archive.clone(), "empty-image.png").expect("Failed to load empty image");

	let tileset = TileSet::new(archive.clone(), "Tileset.png", 16, 16);
	let obj_tileset = TileSet::new(archive.clone(), "Objects.png", 16, 16);

	let tileset_collection = TileSetCollection::new(empty_image.to_owned(), vec![tileset, obj_tileset]);

	main_window.set_selector_tileset(tileset_collection.get_tileset(0).expect(""));
	main_window.set_tilesets(tileset_collection);

	main_window.global::<Functions>().invoke_save_state(); // initial save state

    main_window.run()
}

fn create_tilemap(main_window: Rc<MainWindow>, width: i32, height: i32, layers: i32) {
	let mut layers_vec: Vec<TileLayer> = Vec::with_capacity(layers as usize);

	for i in 0..layers {
		let layer = TileLayer { 
			name: i.to_shared_string(),
			id: i,
			data: ModelRc::from(Rc::new(VecModel::from(vec![0; (width * height) as usize]))),
			width: width,
			height: height,
		};

		layers_vec.push(layer);
	}

	let layer_models = ModelRc::from(Rc::new(VecModel::from(layers_vec)));

	main_window.set_layers(layer_models);
	main_window.set_cols(width);
}

fn load_world(archive: Rc<NamedArchive>, empty_image: Image, main_window: MainWindow, world: SerializableWorld) {
	let mut tilesets: Vec<TileSet> = Vec::with_capacity(world.tilesets.len());

	for tileset in world.tilesets {
		tilesets.push(tileset.to_nonserializable(archive.clone()));
	}

	let tileset_collection = TileSetCollection::new(empty_image, tilesets);

	main_window.set_tilesets(tileset_collection);

	let mut layers: Vec<TileLayer> = Vec::with_capacity(world.tilemaps[0].layers.len());

	for layer in world.tilemaps[0].layers.iter() {
		match layer {
			SerializableTileLayer(tile_layer) => layers.push(tile_layer.to_nonserializable()),
			SerializableObjectLayer(_) => println!("Object layers not yet supported"),
		};
	}

	main_window.set_layers(ModelRc::from(Rc::new(VecModel::from(layers))));
	main_window.set_selected_tileset_index(0);
}