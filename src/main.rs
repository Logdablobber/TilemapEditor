#![windows_subsystem = "console"]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::fmt::Debug;

use bitvec::order::Lsb0;
use iced::advanced::widget::Operation;
use iced::advanced::{Widget, mouse};
use iced::keyboard::Event::KeyReleased;
use iced::window::{Settings, resize_events};
use iced::{Background, Element, Length, Padding, Point, Renderer, Size, Subscription, Task, Theme, Vector, keyboard};
use iced::widget::{Space, column, container, float, stack, themer};
use rfd::FileDialog;

use bitvec::bitvec;

use include_assets::{NamedArchive, include_dir};
use crate::TilemapEvent::SetRandom;
use crate::serialization::tilemap_serializer::TilemapSerializer;
use crate::states::state_manager::StateManager;
use crate::tile_selection::{TileSelection, TileSelectionPoint};
use crate::tilemap::tilemap::TilemapWorld;
use crate::updating::dialog::DialogEvent;
use crate::updating::input::InputEvent;
use crate::updating::state::StateEvent;
use crate::updating::tilemap::TilemapEvent;
use crate::updating::tileset::TilesetEvent;
use crate::widgets::dialog_panel::{self, DialogState};
use crate::widgets::nav_area::nav_area;
use crate::widgets::panel::panel;
use crate::widgets::tilemap_canvas::{MapSelectionState, TilemapCanvas};
use crate::widgets::tileset_canvas::{TilesetCanvas, TilesetSelection};
use crate::widgets::{layer_selector, sidebar, tileset_selector, toolbar};

mod tilesets;
mod utils;
mod serialization;
mod primatives;
mod states;
mod widgets;
mod tilemap;
mod mouse_state;
mod tile_selection;
mod updating;

fn main() -> iced::Result {

	let settings = Settings {
		min_size: Some(Size::new(650.0, 480.0)),

		..Default::default()
	};

	println!("Booting!");

	iced::application(Editor::default, Editor::update, Editor::view)
		.subscription(key_subscription)
		.title("Entropy Editor")
		.window(settings)
		.run()
}

struct Editor {
	world: Rc<RefCell<TilemapWorld>>,
	theme: Theme,
	sidebar_width: f32,
	sidebar_padding: f32,
	sidebar_open: bool,
	selection_state: TileSelection,
	tileset_selection: TilesetSelection,
	map_selection: MapSelectionState,
	state_manager: StateManager,
	current_dialog: DialogState
}

impl Default for Editor {
	fn default() -> Self {
		Self {
			world: Default::default(),
			theme: Theme::Dark,
			sidebar_width: 300.0,
			sidebar_padding: 10.0,
			sidebar_open: true,
			selection_state: Default::default(),
			tileset_selection: Default::default(),
			map_selection: Default::default(),
			current_dialog: Default::default(),
			state_manager: StateManager::new(100)
		}
	}
}

fn load() -> Option<TilemapWorld> {

	let archive = Rc::new(NamedArchive::load(include_dir!("./src/Assets/")));

	let file = FileDialog::new()
											.add_filter("Tilemap", &["etm"])
											.pick_file();

	if let Some(load_file) = file {
		let world = TilemapSerializer::deserialize(load_file.to_str().unwrap()).unwrap();

		return Some(world.as_nonserializable(archive));
	}

	return None;
}

fn key_subscription(_editor: &Editor) -> Subscription<Message> {
	keyboard::listen().map(|event| Message::Input(InputEvent::KeyEvent(event)))
}

#[derive(Clone)]
pub enum Message {
	Input(InputEvent),
	Tileset(TilesetEvent),
	Tilemap(TilemapEvent),
	State(StateEvent),
	Dialog(DialogEvent),
	Run(Arc<Task<()>>),
	None,
}

impl Debug for Message {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Input(arg0) => f.debug_tuple("Input").field(arg0).finish(),
			Self::Tileset(arg0) => f.debug_tuple("Tileset").field(arg0).finish(),
			Self::Tilemap(arg0) => f.debug_tuple("Tilemap").field(arg0).finish(),
			Self::State(arg0) => f.debug_tuple("State").field(arg0).finish(),
			Self::Dialog(arg0) => f.debug_tuple("Dialog").field(arg0).finish(),
			Self::Run(_) => f.debug_tuple("Run").field(&"N/A").finish(),
			Self::None => write!(f, "None"),
		}
	}
}

impl Editor {
	// these are split up by update type
	// each update method is in the updating folder
    fn update(&mut self, message: Message) -> Task<Message> {
		match message {
			Message::Input(event) => {
				return self.update_input(event)
			},

			Message::Tilemap(event) => {
				return self.update_tilemap(event)
			},

			Message::Tileset(event) => {
				return self.update_tileset(event)
			},

			Message::State(event) => {
				return self.update_state(event)
			},

			Message::Dialog(event) => {
				return self.update_dialog(event)
			},

			Message::Run(task) => {
				return task
			},
			_ => {}
		}

		Task::none()
    }

    fn view(&self) -> Element<'_, Message, Theme, Renderer> {

		let tilemap_canvas = TilemapCanvas::view(self.world.clone(), self.selection_state.clone(), self.map_selection.clone());

		let content_offset = if self.sidebar_open {
			self.sidebar_width + self.sidebar_padding * 2.0
		} else {
			self.sidebar_padding
		};
	
		let world_display = 
			container(
			nav_area(Box::new(tilemap_canvas) as Box<dyn Widget<Message, Theme, Renderer>>)
			.additional_offset(Vector::new(content_offset, 0.0))
		);

		let mut content = vec![world_display.into()];

		if self.sidebar_open {

			let side_bar = sidebar::view(self.world.clone(), &self.map_selection, &self.tileset_selection,
															self.sidebar_width,
															self.sidebar_padding);

			content.push(side_bar.into());
		}

		let tool_bar = toolbar::view(&self.selection_state, content_offset, self.sidebar_padding);

		content.push(tool_bar);

		content.push(dialog_panel::view(&self.current_dialog));

		themer(Some(self.theme.clone()),
			stack(content)).background(get_background).into()
		
    }

	fn toggle_sidebar(&mut self) {
		self.sidebar_open = !self.sidebar_open;
	}

	fn load_world(&mut self, world: TilemapWorld) {
		self.world = Rc::new(RefCell::new(world));

		self.state_manager = StateManager::new(100);
		self.state_manager.save_state(&self.world.borrow());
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