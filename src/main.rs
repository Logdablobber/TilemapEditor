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
	zoom_scale: f32,
	mouse: MouseState,
	world_offset: Vector,
	nav_enabled: bool // if you can move around using left mouse. If this this false, middle click to drag will still be enabled
}

#[derive(Default)]
struct Editor {
	state: State
}

impl Default for State {
	fn default() -> Self {
		Self {
			world: Default::default(),
			zoom_scale: 1.0_f32,
			mouse: Default::default(),
			world_offset: Default::default(),
			nav_enabled: true,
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
			Message::ScrollEvent(delta) => {
				if let mouse::ScrollDelta::Lines { x: _, y} = delta {

					if y == 0.0 {
						return;
					}

					let old_scale = self.state.zoom_scale;

					let scale_delta = 1.0 / (1.0 + y * -globals::SCROLL_SPEED);
					self.state.zoom_scale = clamp_f32(globals::MIN_ZOOM, globals::MAX_ZOOM, scale_delta * self.state.zoom_scale);

					let zoom_scale_inverse = 1.0 / self.state.zoom_scale;

					let offset_scale = (old_scale - self.state.zoom_scale) * zoom_scale_inverse;
					self.state.world_offset += self.state.mouse.pos * offset_scale;

					
					self.state.mouse.pos *= old_scale * zoom_scale_inverse;
					
				}
			},
			Message::MoveEvent(pos) => {
				self.process_movement(pos);
			},
			Message::MouseEvent(event) => {
				self.process_mouse(event);
			}
			_ => {}
		}

    }

    fn view(&self) -> Container<'_, Message, Theme, Renderer> {

		/*mouse_area(
			TilemapCanvas::view(&self.state.world, self.state.world_offset, self.state.zoom_scale)
	
		)
			.on_scroll(Message::ScrollEvent)
			.on_press(Message::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Left)))
			.on_release(Message::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Left)))
			.on_right_press(Message::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Right)))
			.on_right_release(Message::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Right)))
			.on_middle_press(Message::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Middle)))
			.on_middle_release(Message::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Middle)))
			.on_move(Message::MoveEvent)*/

		let tilemap_canvas = TilemapCanvas::view(self.state.world.clone(), self.state.world_offset, self.state.zoom_scale);

		container(nav_area(Box::new(tilemap_canvas) as Box<dyn Widget<Message, Theme, Renderer>>))
    }

	fn load_world(&mut self, world: TilemapWorld) {
		self.state.world = RefCell::new(world);
		self.state.world.borrow_mut().build_maps();

		self.state.zoom_scale = 1.0;
		self.state.world_offset = Vector::ZERO;
	}

	fn process_mouse(&mut self, event: mouse::Event) {
		match event {
			mouse::Event::ButtonPressed(button) => {
				match button {
					mouse::Button::Left => {
						self.state.mouse.left_down = true;
					},
					mouse::Button::Right => {
						self.state.mouse.right_down = true;
					},
					mouse::Button::Middle => {
						self.state.mouse.middle_down = true;
					},
					_ => {
						println!("Mouse button not implemented");
					}
				}
			},
			mouse::Event::ButtonReleased(button) => {
				match button {
					mouse::Button::Left => {
						self.state.mouse.left_down = false;
					},
					mouse::Button::Right => {
						self.state.mouse.right_down = false;
					},
					mouse::Button::Middle => {
						self.state.mouse.middle_down = false;
					},
					_ => {
						println!("Mouse button not implemented");
					}
				}
			},
			_ => {
				println!("Mouse event not implemented");
			}
		}
	}

	fn process_movement(&mut self, pos: Point) {
		let new_pos = Vector::new(pos.x / self.state.zoom_scale, pos.y / self.state.zoom_scale);

		if (self.state.nav_enabled && self.state.mouse.left_down) || self.state.mouse.middle_down {
			let delta = new_pos - self.state.mouse.pos;

			self.state.world_offset += delta;
		}

		self.state.mouse.pos = new_pos;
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