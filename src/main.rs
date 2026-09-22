use std::cell::RefCell;
use std::cmp::{max, min};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use bitvec::order::Lsb0;
use iced::advanced::{Widget, mouse};
use iced::keyboard::Event::KeyReleased;
use iced::{Background, Element, Length, Padding, Point, Rectangle, Renderer, Size, Subscription, Theme, Vector, keyboard};
use iced::widget::{Space, column, container, stack, themer};
use rfd::FileDialog;

use bitvec::bitvec;

use include_assets::{NamedArchive, include_dir};
use crate::TileEvent::SetRandom;
use crate::serialization::tilemap_serializer::TilemapSerializer;
use crate::tile_selection::{TileSelection, TileSelectionPoint};
use crate::tilemap::tilemap::TilemapWorld;
use crate::widgets::nav_area::{NavArea, nav_area};
use crate::widgets::panel::panel;
use crate::widgets::tilemap_canvas::{MapSelectionState, TilemapCanvas, TilemapState};
use crate::widgets::tileset_canvas::{TilesetCanvas, TilesetSelection};
use crate::widgets::{layer_selector, tileset_selector};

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
	tileset_selection: TilesetSelection,
	map_selection: MapSelectionState,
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
			map_selection: Default::default()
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
	keyboard::listen().map(|event| Message::Input(InputEvent::KeyEvent(event)))
}

#[derive(Debug, Clone)]
pub enum Message {
	Input(InputEvent),
	Tileset(TilesetEvent),
	Tile(TileEvent),
	None,
}

#[derive(Debug, Clone)]
pub enum InputEvent {
	KeyEvent(keyboard::Event),
	ScrollEvent(mouse::ScrollDelta),
	MoveEvent(Point),
	MouseEvent(mouse::Event),
}

#[derive(Debug, Clone)]
pub enum TilesetEvent {
	ToggleSidebar,
	ClearTilesetSelection(bool),
	SetTilesetSelection(Point<usize>, bool),
	ToggleTilesetSelection(Point<usize>),
	SetTilesetRect(Point<usize>, Point<usize>, bool),
	SetActiveTileset(u32),
	SetActiveTilesetName(String),
}

#[derive(Debug, Clone)]
pub enum TileEvent {
	SetTile(usize, usize),
	EraseTile(usize, usize),
	UpdateSelection,
	RandomizeSelection,
	SetRandom(bool),
	SetActiveLayer(u32),
	SetActiveLayerName(String),
	SetActiveLayerEnabled(bool),
}

impl Editor {
    fn update(&mut self, message: Message) {
		match message {
			Message::Input(event) => {
				match event {
					InputEvent::KeyEvent(event) => {
						match event {
							KeyReleased { key, modified_key: _, physical_key: _, location: _, modifiers: _ } => {
								if let keyboard::Key::Character(c) = key {
									if c == "p" && let Some(world) = load() {
										self.load_world(world);
									}
									else if c == "l" {
										self.update(Message::Tileset(TilesetEvent::ToggleSidebar));
									}
									else if c == "r" {
										self.update(Message::Tile(SetRandom(!self.selection_state.random_enabled)));
									}
								}
							},
							_ => {}
						}
					},
					_ => {}
				}
			},

			Message::Tile(event) => {
				match event {
					TileEvent::SetTile(x, y) => {
						if let Some(selected_map) = self.map_selection.selected_map &&
							let Some(selected_layer) = self.map_selection.selected_layer {
							
							if self.selection_state.random_enabled {
								if self.selection_state.selected_tiles.len() == 0 {
									return;
								}

								let selection = self.selection_state.selected_tiles[self.selection_state.random_index].tile_id;

								self.world.borrow_mut().set_tile(selected_map, selected_layer, x, y, selection);
								return;
							}
							self.world.borrow_mut().set_tiles(selected_map, selected_layer, x, y, &self.selection_state);
						}
					},
					TileEvent::EraseTile(x, y) => {
						if let Some(selected_map) = self.map_selection.selected_map &&
							let Some(selected_layer) = self.map_selection.selected_layer {

							self.world.borrow_mut().set_tile(selected_map, selected_layer, x, y, 0);
						}
					}
					TileEvent::UpdateSelection => {
						TilesetCanvas::update_selection_borders(&mut self.tileset_selection);

						// this is to make sure world is dropped
						// so that I can call the update random event
						// rust is annoying
						{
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
						}

						if self.selection_state.random_enabled {
							self.update(Message::Tile(TileEvent::RandomizeSelection));
						}
					},
					TileEvent::RandomizeSelection => {
						let selection_count = self.selection_state.selected_tiles.len();

						if selection_count <= 1 {
							self.selection_state.random_index = 0;
							return;
						}

						self.selection_state.random_index = rand::random_range(0..selection_count);
					},
					TileEvent::SetRandom(value) => {
						self.selection_state.random_enabled = value;

						if value {
							self.update(Message::Tile(TileEvent::RandomizeSelection));
						}
					},
					TileEvent::SetActiveLayer(id) => {
						if self.map_selection.selected_map.is_none() {
							return;
						}

						let world = self.world.borrow();

						let map = world.get_map(self.map_selection.selected_map.unwrap());

						if map.is_none() {
							return;
						}

						if map.unwrap().get_layer(id).is_none() {
							return;
						}

						self.map_selection.selected_layer = Some(id);
					},
					TileEvent::SetActiveLayerName(name) => {
						if self.map_selection.selected_map.is_none() || self.map_selection.selected_layer.is_none() {
							return;
						}

						let mut world = self.world.borrow_mut();

						let map = world.get_map_mut(self.map_selection.selected_map.unwrap());

						if map.is_none() {
							return;
						}

						let layer = map.unwrap().get_layer_mut(self.map_selection.selected_layer.unwrap());

						if layer.is_none() {
							return;
						}

						let layer = layer.unwrap();

						layer.set_name(name.clone());
					},
					TileEvent::SetActiveLayerEnabled(enabled) => {
						if self.map_selection.selected_map.is_none() || self.map_selection.selected_layer.is_none() {
							return;
						}

						let mut world = self.world.borrow_mut();

						let map = world.get_map_mut(self.map_selection.selected_map.unwrap());

						if map.is_none() {
							return;
						}

						let layer = map.unwrap().get_layer_mut(self.map_selection.selected_layer.unwrap());

						if layer.is_none() {
							return;
						}

						let layer = layer.unwrap();

						layer.set_enabled(enabled);
					}
				}
			},

			Message::Tileset(event) => {
				match event {
					TilesetEvent::ToggleSidebar => {
						self.toggle_sidebar();
					},
					TilesetEvent::ClearTilesetSelection(suppress_update) => {
						for row in &mut self.tileset_selection.selected_tiles {
							for i in 0..row.len() {
								row.set(i, false);
							}
						}
						
						if suppress_update {
							return;
						}

						self.update(Message::Tile(TileEvent::UpdateSelection));
					},
					TilesetEvent::SetTilesetSelection(selection, value) => {

						self.update(Message::Tileset(TilesetEvent::ClearTilesetSelection(true)));

						let mut rows = self.tileset_selection.selected_tiles.len();
						if rows == 0 {
							// if the map is empty, try reinitalizing it
							self.update(Message::Tileset(TilesetEvent::SetActiveTileset(self.tileset_selection.selected_tileset)));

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

						self.update(Message::Tile(TileEvent::UpdateSelection));
					},
					TilesetEvent::ToggleTilesetSelection(selection) => {

						let mut rows = self.tileset_selection.selected_tiles.len();
						if rows == 0 {
							// if the map is empty, try reinitalizing it
							self.update(Message::Tileset(TilesetEvent::SetActiveTileset(self.tileset_selection.selected_tileset)));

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

						self.update(Message::Tile(TileEvent::UpdateSelection));
					},
					TilesetEvent::SetTilesetRect(start, end, value) => {

						let mut rows = self.tileset_selection.selected_tiles.len();
						if rows == 0 {
							// if the map is empty, try reinitalizing it
							self.update(Message::Tileset(TilesetEvent::SetActiveTileset(self.tileset_selection.selected_tileset)));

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

						self.update(Message::Tile(TileEvent::UpdateSelection));
					},
					TilesetEvent::SetActiveTileset(id) => {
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

						self.update(Message::Tile(TileEvent::UpdateSelection));
					},
					TilesetEvent::SetActiveTilesetName(name) => {
						let world = self.world.clone();
						let world = world.borrow();

						let tileset = world.tilesets.get_tileset_by_name(name);

						if let Some(tileset) = tileset {
							self.update(Message::Tileset(TilesetEvent::SetActiveTileset(tileset.id)));
						}
					},
				}
			},
			_ => {}
		}
    }

    fn view(&self) -> Element<'_, Message, Theme, Renderer> {

		let tilemap_canvas = TilemapCanvas::view(self.world.clone(), self.selection_state.clone(), self.map_selection.clone());
	
		let world_display = 
			container(
			nav_area(Box::new(tilemap_canvas) as Box<dyn Widget<Message, Theme, Renderer>>)
			.additional_offset(Vector::new(self.sidebar_width + self.sidebar_padding * 2.0, 0.0))
		);

		let tileset_canvas = TilesetCanvas::view(self.world.clone(), self.tileset_selection.clone());

		let side_bar = 
			panel(
				column![

					Space::new().height(10.0),

					layer_selector::view(self.world.clone(), self.map_selection.clone(), 20.0),

					Space::new().height(10.0),
					
					tileset_selector::view(self.world.clone(), &self.tileset_selection),

					Space::new().height(10.0),

					container(
						nav_area(Box::new(tileset_canvas) as Box<dyn Widget<Message, Theme, Renderer>>)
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