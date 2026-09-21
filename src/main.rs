use std::cell::RefCell;
use std::cmp::{max, min};
use std::rc::Rc;
use std::time::Duration;

use bitvec::order::Lsb0;
use iced::advanced::{Widget, mouse};
use iced::alignment::{Horizontal, Vertical};
use iced::keyboard::Event::KeyReleased;
use iced::wgpu::wgc::binding_model::CreateBindGroupError::MissingTextureUsage;
use iced::{Background, Element, Length, Padding, Point, Rectangle, Renderer, Size, Subscription, Theme, Vector, keyboard};
use iced::widget::{Space, column, container, float, scrollable, space, stack, text, themer};
use iced_anim::animation::animation;
use iced_anim::transition::Curve;
use iced_anim::{Animated, AnimationBuilder, Easing};
use rfd::FileDialog;

use bitvec::bitvec;

use include_assets::{NamedArchive, include_dir};
use crate::Message::SetActiveTileset;
use crate::mouse_state::MouseState;
use crate::serialization::tilemap_serializer::TilemapSerializer;
use crate::tile_selection::{TileSelection, TileSelectionPoint};
use crate::tilemap::tilemap::TilemapWorld;
use crate::tilesets::tileset::Tileset;
use crate::utils::globals;
use crate::utils::math::clamp_f32;
use crate::widgets::nav_area::{NavArea, nav_area};
use crate::widgets::panel::panel;
use crate::widgets::tilemap_canvas::{MapSelectionState, TilemapCanvas, TilemapState};
use crate::widgets::tileset_canvas::{TilesetCanvas, TilesetSelection};
use crate::widgets::tileset_selector;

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

struct Editor {
	world: Rc<RefCell<TilemapWorld>>,
	theme: Theme,
	sidebar_width: f32,
	sidebar_padding: f32,
	sidebar_open: bool,
	selection_state: TileSelection,
	tileset_selection: TilesetSelection
}

impl Default for Editor {
	fn default() -> Self {
		Self {
			world: Default::default(),
			theme: Theme::Dark,
			sidebar_width: 300.0,
			sidebar_padding: 0.0,
			sidebar_open: true,
			selection_state: TileSelection { selected_tiles: vec![TileSelectionPoint {x: 0, y: 0, tile_id: 62}], },
			tileset_selection: TilesetSelection { selected_tileset: 1, selected_tiles: vec![], tile_borders: vec![] }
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
	SetTile(MapSelectionState),
	ToggleSidebar,
	ClearTilesetSelection(bool),
	SetTilesetSelection(Point<usize>, bool),
	ToggleTilesetSelection(Point<usize>),
	SetTilesetRect(Point<usize>, Point<usize>, bool),
	SetActiveTileset(u32),
	SetActiveTilesetName(String),
	UpdateSelection,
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
							else if c == "l" {
								self.update(Message::ToggleSidebar);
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
					
					self.world.borrow_mut().set_tiles(selected_map, selected_layer, mouse_x, mouse_y, &self.selection_state);
				}
			},
			Message::ToggleSidebar => {
				self.toggle_sidebar();
			},
			Message::ClearTilesetSelection(suppress_update) => {
				for row in &mut self.tileset_selection.selected_tiles {
					for i in 0..row.len() {
						row.set(i, false);
					}
				}
				
				if suppress_update {
					return;
				}

				self.update(Message::UpdateSelection);
			},
			Message::SetTilesetSelection(selection, value) => {

				self.update(Message::ClearTilesetSelection(true));

				let mut rows = self.tileset_selection.selected_tiles.len();
				if rows == 0 {
					// if the map is empty, try reinitalizing it
					self.update(Message::SetActiveTileset(self.tileset_selection.selected_tileset));

					rows = self.tileset_selection.selected_tiles.len();

					// if it's still empty, then fuck off
					if rows == 0 {
						return;
					}
				}
				let cols = self.tileset_selection.selected_tiles[0].len();

				if selection.x >= cols || selection.y >= rows {
					return;
				}

				self.tileset_selection.selected_tiles[selection.y].set(selection.x, value);

				self.update(Message::UpdateSelection);
			},
			Message::ToggleTilesetSelection(selection) => {

				let mut rows = self.tileset_selection.selected_tiles.len();
				if rows == 0 {
					// if the map is empty, try reinitalizing it
					self.update(Message::SetActiveTileset(self.tileset_selection.selected_tileset));

					rows = self.tileset_selection.selected_tiles.len();

					// if it's still empty, then fuck off
					if rows == 0 {
						return;
					}
				}
				let cols = self.tileset_selection.selected_tiles[0].len();

				if selection.x >= cols || selection.y >= rows {
					return;
				}

				let value = self.tileset_selection.selected_tiles[selection.y][selection.x];
				self.tileset_selection.selected_tiles[selection.y].set(selection.x, !value);

				self.update(Message::UpdateSelection);
			},
			Message::SetTilesetRect(start, end, value) => {

				let mut rows = self.tileset_selection.selected_tiles.len();
				if rows == 0 {
					// if the map is empty, try reinitalizing it
					self.update(Message::SetActiveTileset(self.tileset_selection.selected_tileset));

					rows = self.tileset_selection.selected_tiles.len();

					// if it's still empty, then fuck off
					if rows == 0 {
						return;
					}
				}

				let cols = self.tileset_selection.selected_tiles[0].len();

				let start_x = max(min(start.x, end.x), 0);
				let start_y = max(min(start.y, end.y), 0);
				let end_x = min(max(start.x, end.x) + 1, cols);
				let end_y = min(max(start.y, end.y) + 1, rows);

				for y in start_y..end_y {
					for x in start_x..end_x {
						self.tileset_selection.selected_tiles[y].set(x, value);
					}
 				}

				self.update(Message::UpdateSelection);
			},
			Message::SetActiveTileset(id) => {
				let world = self.world.clone();
				let world = world.borrow();

				let tileset = world.tilesets.get_tileset_by_id(id);

				if tileset.is_none() {
					println!("Tileset with id {} does not exist", id);
					return;				
				}

				let tileset = tileset.unwrap();

				self.tileset_selection.selected_tileset = id;
				
				let rows = tileset.rows as usize;
				let cols = tileset.cols as usize;

				self.tileset_selection.selected_tiles = Vec::with_capacity(rows);

				for _ in 0..rows {
					let row = bitvec![u8, Lsb0; 0; cols];

					self.tileset_selection.selected_tiles.push(row);
				}

				self.update(Message::UpdateSelection);
			},
			Message::SetActiveTilesetName(name) => {
				let world = self.world.clone();
				let world = world.borrow();

				let tileset = world.tilesets.get_tileset_by_name(name);

				if let Some(tileset) = tileset {
					self.update(Message::SetActiveTileset(tileset.id));
				}
			},
			Message::UpdateSelection => {
				TilesetCanvas::update_selection_borders(&mut self.tileset_selection);

				let world = self.world.borrow();
				let tileset = world.tilesets.get_tileset_by_id(self.tileset_selection.selected_tileset);

				if tileset.is_none() {
					return;
				}
				let tileset = tileset.unwrap();

				let cols = tileset.cols as usize;
				let rows = tileset.rows as usize;

				let mut left = usize::MAX;
				let mut top = usize::MAX;
				let mut selection = vec![];

				for y in 0..rows {
					for x in 0..cols {
						if !self.tileset_selection.selected_tiles[y][x] {
							continue;
						}

						if x < left {
							left = x;
						}

						if y < top {
							top = y;
						}

						let tile_id = (tileset.first_guid + y * cols + x) as u32;

						selection.push(TileSelectionPoint::new(x, y, tile_id));
					}
				}

				selection = selection.iter().map(|pt| {
					TileSelectionPoint {
						x: pt.x - left,
						y: pt.y - top,
						tile_id: pt.tile_id
					}
				}).collect();

				self.selection_state.selected_tiles = selection;
			},
			_ => {}
		}
    }

    fn view(&self) -> Element<'_, Message, Theme, Renderer> {

		let tilemap_canvas = TilemapCanvas::view(self.world.clone(), self.selection_state.clone());
	
		let world_display = 
			container(
			nav_area(Box::new(tilemap_canvas) as Box<dyn Widget<Message, Theme, Renderer>>)
			.additional_offset(Vector::new(self.sidebar_width + self.sidebar_padding * 2.0, 0.0))
		);

		let tileset_canvas = TilesetCanvas::view(self.world.clone(), self.tileset_selection.clone());

		let side_bar = 
			panel(
				column![
					
					tileset_selector::view(self.world.clone(), &self.tileset_selection),

					Space::new().height(10.0),

					container(
						nav_area(Box::new(tileset_canvas) as Box<dyn Widget<Message, Theme, Renderer>>)
						.logical_offset(Vector::new(self.sidebar_padding, 0.0))
						//.max_offset(Vector::ZERO)
					).width(Length::Fill).height(Length::Fill).clip(true)
				].into(), 
				Padding::new(10.0), self.sidebar_width,
				self.sidebar_padding,
				self.sidebar_padding);

		let mut content = vec![world_display.into()];

		if self.sidebar_open {
			content.push(side_bar.into());
		}

		themer(Some(self.theme.clone()),
			stack(content)).background(get_background).into()
		
    }

	fn toggle_sidebar(&mut self) {
		self.sidebar_open = !self.sidebar_open;
	}

	fn load_world(&mut self, world: TilemapWorld) {
		self.world = Rc::new(RefCell::new(world));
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