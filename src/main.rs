use std::rc::Rc;

use iced::advanced::mouse;
use iced::alignment::{Horizontal, Vertical};
use iced::keyboard::Event::KeyReleased;
use iced::{Length, Point, Rectangle, Size, Subscription, Vector, keyboard};
use iced::widget::{Container, Float, MouseArea, Responsive, Scrollable, container, float, mouse_area, responsive};
use rfd::FileDialog;

use include_assets::{NamedArchive, include_dir};
use crate::serialization::tilemap_serializer::TilemapSerializer;
use crate::tilemap::tilemap::TilemapWorld;
use crate::utils::globals;
use crate::utils::math::clamp_f32;
use crate::widgets::tilemap_canvas::TilemapCanvas;

mod tilesets;
mod utils;
mod serialization;
mod primatives;
mod states;
mod widgets;
mod tilemap;

fn main() -> iced::Result {
	iced::application(Editor::default, Editor::update, Editor::view)
		.subscription(key_subscription)
		.title("Entropy Editor")
		.run()
}

struct Editor {
	world: TilemapWorld,
	zoom_scale: f32,
	mouse_pos: Point,
	world_offset: Vector,
}

impl Default for Editor {
	fn default() -> Self {
		Self {
			world: Default::default(),
			zoom_scale: 1.0_f32,
			mouse_pos: Default::default(),
			world_offset: Default::default()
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
enum Message {
	KeyEvent(keyboard::Event),
	ScrollEvent(mouse::ScrollDelta),
	MoveEvent(Point),
	LeftPress
}

impl Editor {
    fn update(&mut self, message: Message) {
		match message {
			Message::KeyEvent(event) => {
				match event {
					KeyReleased { key, modified_key: _, physical_key: _, location: _, modifiers: _ } => {
						if let keyboard::Key::Character(c) = key {
							if c == "p" && let Some(world) = load() {
								self.world = world;
								self.world.build_maps();
							}
						}
					},
					_ => {}
				}
			},
			Message::ScrollEvent(delta) => {
				if let mouse::ScrollDelta::Lines { x: _, y} = delta {

					if y == 0.0 {
						return;
					}

					
					// replace self.world_offset with the distance between the mouse cursor and the origin of the zoom
					let previous_offset = Vector::new(self.mouse_pos.x / self.zoom_scale, self.mouse_pos.y / self.zoom_scale);

					println!("{} {}", self.mouse_pos.x, self.mouse_pos.y);

					let scale_delta = 1.0 / (1.0 + y * globals::SCROLL_SPEED);
					self.zoom_scale = clamp_f32(globals::MIN_ZOOM, globals::MAX_ZOOM, scale_delta * self.zoom_scale);

					let new_offset = Vector::new(self.mouse_pos.x / self.zoom_scale, self.mouse_pos.y / self.zoom_scale);

					self.world_offset += new_offset - previous_offset;
				}
			},
			Message::MoveEvent(pos) => {
				self.mouse_pos = pos;
			}
			_ => {}
		}

    }

    fn view(&self) -> Responsive<'_, Message> {


		responsive(
			Self::get_elements
		)
		
    }

	fn get_elements(_size: Size) -> Float {
		float(mouse_area(
			TilemapCanvas::view(&self.world, self.world_offset)
	
		)
			.on_scroll(Message::ScrollEvent)
			.on_press(Message::LeftPress)
			.on_move(Message::MoveEvent))
			.scale(self.zoom_scale)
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