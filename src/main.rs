use core::arch;
use std::fs::File;
use std::io::Write;
use std::rc::Rc;

use iced::widget::{Column, Container, button, container, text};
use raw_input::Key;
use rfd::FileDialog;
use slint::{ComponentHandle, Image, ModelRc, ToSharedString, VecModel};

use include_assets::{NamedArchive, include_dir};

use crate::serialization::serializable_layer::SerializableLayer::{self, SerializableObjectLayer, SerializableTileLayer};
use crate::serialization::serializable_world::SerializableWorld;
use crate::serialization::tilemap_serializer::TilemapSerializer;
use crate::tilemap::tilemap::TilemapWorld;
use crate::utils::funcs::Funcs;
use crate::utils::image_loader::ImageLoader;
use crate::utils::input_manager::{self, InputManager, KeyEvent};
use crate::utils::renderer::Renderer;
use crate::widgets::tilemap_canvas::TilemapCanvas;

mod tilesets;
mod utils;
mod serialization;
mod primatives;
mod states;
mod widgets;
mod tilemap;

slint::include_modules!();

fn p_pressed() {
	println!("P Pressed");
}

fn on_load() -> Message {

	let file = FileDialog::new()
											.add_filter("Tilemap", &[".etm"])
											.pick_file();

	if let Some(load_file) = file {
		let world = TilemapSerializer::deserialize(load_file.to_str().unwrap()).unwrap();

		return Message::Load(world.as_nonserializable());
	}

	return Message::None;
}

fn main() -> iced::Result {
    //let main_window = Rc::new(MainWindow::new()?);
	let mut input_manager = InputManager::new();

	input_manager.add_keybind(KeyEvent::Up(Key::KeyP), p_pressed);

	iced::run(Editor::update, Editor::view)

	/*Funcs::init(main_window.clone(), archive.clone());

	create_tilemap(main_window.clone(), 10, 10, 3);
	main_window.set_size(64.0);

	let tileset = TileSet::new(archive.clone(), "Tileset.png", 16, 16);
	let obj_tileset = TileSet::new(archive.clone(), "Objects.png", 16, 16);

	let tileset_collection = TileSetCollection::new(vec![tileset, obj_tileset]);

	main_window.set_selector_tileset(tileset_collection.get_tileset(0).expect(""));
	main_window.set_tilesets(tileset_collection);

	main_window.global::<Functions>().invoke_save_state(); // initial save state

    main_window.run()*/
}

#[derive(Default)]
struct Editor {
	world: TilemapWorld
}

#[derive(Debug, Clone)]
enum Message {
	None,
    Load(TilemapWorld)
}

impl Editor {
    fn update(&mut self, message: Message) {
		match message {
			Message::Load(world) => {
				self.world = world;
			},
			_ => {}
		}

    }

    fn view(&self) -> Container<'_, Message> {
		let archive = Rc::new(NamedArchive::load(include_dir!("./src/Assets/")));

		let tileset = TileSet::new(archive.clone(), "Tileset.png", 16, 16);
		let obj_tileset = TileSet::new(archive.clone(), "Objects.png", 16, 16);

		let tileset_collection = TileSetCollection::new(vec![tileset, obj_tileset]);

		let layer = TilemapTileLayer {
			name: "N/a".to_string(),
			data: vec![52, 52, 52, 52, 52, 52, 52, 52, 52],
			rows: 3,
			cols: 3,
			tile_width: 16,
			tile_height: 16,
			image: Funcs::build_layer(tileset_collection, vec![40, 40, 40, 40, 40, 40, 40, 40, 40], 3, 3, 16, 16, tiny_skia::Color::TRANSPARENT)
		};

        container(
            TilemapCanvas::view(self.world.tilemaps[0])
		)
    }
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