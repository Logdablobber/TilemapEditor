use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::{Widget, mouse};
use iced::alignment::{Horizontal, Vertical};
use iced::keyboard::Event::KeyReleased;
use iced::{Background, Element, Length, Padding, Point, Rectangle, Renderer, Size, Subscription, Theme, Vector, keyboard};
use iced::widget::{Space, column, container, float, scrollable, space, stack, text, themer};
use rfd::FileDialog;

use include_assets::{NamedArchive, include_dir};
use crate::mouse_state::MouseState;
use crate::serialization::tilemap_serializer::TilemapSerializer;
use crate::tile_selection::TileSelection;
use crate::tilemap::tilemap::TilemapWorld;
use crate::utils::globals;
use crate::utils::math::clamp_f32;
use crate::widgets::nav_area::{NavArea, nav_area};
use crate::widgets::tilemap_canvas::{MapSelectionState, TilemapCanvas, TilemapState};

mod tilesets;
mod utils;
mod serialization;
mod primatives;
mod states;
mod widgets;
mod tilemap;
mod mouse_state;
mod tile_selection;

fn main() -> iced::Result {
	iced::application(Editor::default, Editor::update, Editor::view)
		.subscription(key_subscription)
		.title("Entropy Editor")
		.run()
}

struct State {
	world: Rc<RefCell<TilemapWorld>>,
}

struct Editor {
	state: State,
	theme: Theme,
	sidebar_width: f32,
	sidebar_padding: f32,
	sidebar_position: f32,
	selection_state: TileSelection,
}

impl Default for State {
	fn default() -> Self {
		Self {
			world: Default::default(),
		}
	}
}

impl Default for Editor {
	fn default() -> Self {
		Self {
			state: Default::default(),
			theme: Theme::Dark,
			sidebar_width: 300.0,
			sidebar_padding: 10.0,
			sidebar_position: 0.0,
			selection_state: TileSelection { selected_tiles: vec![62], selection_width: 1, selection_height: 1 }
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
	MouseEvent(mouse::Event),
	SetTile(MapSelectionState)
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
			Message::SetTile(state) => {
				if let Some(selected_map) = state.selected_map &&
					let Some(selected_layer) = state.selected_layer &&
					let Some(mouse_x) = state.mouse_tile_x &&
					let Some(mouse_y) = state.mouse_tile_y {
					
					self.state.world.borrow_mut().set_tiles(selected_map, selected_layer, mouse_x as u32, mouse_y as u32, &self.selection_state);
				}
			}
			_ => {}
		}
    }

    fn view(&self) -> Element<'_, Message, Theme, Renderer> {

		let tilemap_canvas = TilemapCanvas::view(self.state.world.clone(), self.selection_state.clone());

		let world_display = container(
			nav_area(Box::new(tilemap_canvas) as Box<dyn Widget<Message, Theme, Renderer>>)
			.additional_offset(Vector::new(self.sidebar_position + self.sidebar_width + self.sidebar_padding * 2.0, 0.0))
		).into();

		let translation_fn: Box<dyn Fn(Rectangle, Rectangle) -> Vector> = Box::new(|bounds, viewport| self.translate_sidebar(bounds, viewport));

		let side_bar = float(
			column![
				Space::new().height(Length::Fixed(self.sidebar_padding)),

				container(
						scrollable(column!["Hi", "Hi"])
				).style(container::rounded_box)
				.padding(Padding::new(10.0))
				.height(Length::Fill)
				.width(Length::Fixed(self.sidebar_width)),

				Space::new().height(Length::Fixed(self.sidebar_padding)),
			]
		).translate(translation_fn).into();

		themer(Some(self.theme.clone()),
			stack(vec![
			world_display,
			side_bar
		])).background(get_background).into()
    }

	fn load_world(&mut self, world: TilemapWorld) {
		self.state.world = Rc::new(RefCell::new(world));
	}

	fn translate_sidebar(&self, _border: Rectangle, _viewport: Rectangle) -> Vector {
		return Vector::new(self.sidebar_position + self.sidebar_padding, 0.0);
	}
}

fn get_background(theme: &Theme) -> Background {
	return Background::Color(theme.palette().background);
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