use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::{Widget, mouse};
use iced::alignment::{Horizontal, Vertical};
use iced::keyboard::Event::KeyReleased;
use iced::{Length, Point, Rectangle, Renderer, Size, Subscription, Theme, Vector, keyboard};
use iced::widget::{Container, Float, MouseArea, Responsive, Scrollable, container, float, mouse_area, responsive};
use rfd::FileDialog;

use include_assets::{NamedArchive, include_dir};
use crate::mouse_state::MouseState;
use crate::serialization::tilemap_serializer::TilemapSerializer;
use crate::tilemap::tilemap::TilemapWorld;
use crate::utils::globals;
use crate::utils::math::clamp_f32;
use crate::widgets::nav_area::{NavArea, nav_area};
use crate::widgets::tilemap_canvas::TilemapCanvas;

mod tilesets;
mod utils;
mod serialization;
mod primatives;
mod states;
mod widgets;
mod tilemap;
mod mouse_state;

fn main() -> iced::Result {
	iced::application(Editor::default, Editor::update, Editor::view)
		.subscription(key_subscription)
		.title("Entropy Editor")
		.run()
}

struct SelectionState {
	selected_map: usize,

}

struct State {
	world: RefCell<TilemapWorld>,
}

#[derive(Default)]
struct Editor {
	state: State
}

impl Default for State {
	fn default() -> Self {
		Self {
			world: Default::default()
		}
	}
}

fn load() -> Option<TilemapWorld> {

	let archive = Rc::new(NamedArchive::load(include_dir!("./src/Assets/")));

	let file = FileDialog::new()
											.add_filter("Tilemap", &[".etm"])
											.pick_file();

	if let Some(load_file) = file {
		let world = TilemapSerializer::deserialize(load_file.to_str().unwrap()).unwrap();

		return Some(world.as_nonserializable(archive));
	}

	return None;
}

fn key_subscription(_editor: &Editor) -> Subscription<Message> {
	keyboard::listen().map(Message::KeyEvent)
}

#[derive(Debug, Clone)]
pub enum Message {
	KeyEvent(keyboard::Event),
	ScrollEvent(mouse::ScrollDelta),
	MoveEvent(Point),
	MouseEvent(mouse::Event)
}

impl Editor {
    fn update(&mut self, message: Message) {
		match message {
			Message::KeyEvent(event) => {
				match event {
					KeyReleased { key, modified_key: _, physical_key: _, location: _, modifiers: _ } => {
						if let keyboard::Key::Character(c) = key {
							if c == "p" && let Some(world) = load() {
								self.load_world(world);
							}
						}
					},
					_ => {}
				}
			},
			_ => {}
		}
    }

    fn view(&self) -> Container<'_, Message, Theme, Renderer> {

		let tilemap_canvas = TilemapCanvas::view(self.state.world.clone());

		container(nav_area(Box::new(tilemap_canvas) as Box<dyn Widget<Message, Theme, Renderer>>))
    }

	fn load_world(&mut self, world: TilemapWorld) {
		self.state.world = RefCell::new(world);
		self.state.world.borrow_mut().build_maps();
	}
}



/*fn create_tilemap(width: i32, height: i32, layers: i32) {
	let mut layers_vec: Vec<TilemapLayer> = Vec::with_capacity(layers as usize);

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
}*/