use std::cmp::max;

use iced::Task;

use crate::{Editor, Message, tile_selection::TileSelectionPoint, tilemap::tilemap::TilemapLayer::TileLayer, updating::tileset::TilesetEvent, widgets::tilemap_canvas::TilemapCanvas};

#[derive(Debug, Clone)]
pub enum TilemapEvent {
	SetTile(usize, usize),
	EraseTile(usize, usize),
	ToggleRandom,
	SetRandom(bool),
	ToggleSelectionMode,
	SetSelectionMode(bool),
	SetActiveLayer(u32),
	SetActiveLayerName(String),
	SetActiveLayerEnabled(bool),
	ResetDragSelection,
	SetDragSelection(usize, usize, usize, usize),
	PickupSelection,
	MoveSelection(i32, i32),
}

impl Editor {
	pub fn update_tilemap(&mut self, event: TilemapEvent) -> Task<Message> {
		match event {
			TilemapEvent::SetTile(x, y) => {
				if let Some(selected_map) = self.map_selection.selected_map &&
					let Some(selected_layer) = self.map_selection.selected_layer {
					
					if self.selection_state.random_enabled && !self.selection_state.selection_enabled {
						if self.selection_state.selected_tiles.len() == 0 {
							return Task::none();
						}

						if !TilemapCanvas::is_in_selection(x, y, &self.selection_state) {return Task::none();}

						let selection = self.selection_state.selected_tiles[self.selection_state.random_index].tile_id;

						self.world.borrow_mut().set_tile(selected_map, selected_layer, x, y, selection);
						return Task::none();
					}
					self.world.borrow_mut().set_tiles(selected_map, selected_layer, x, y, &self.selection_state);
				}
			},
			TilemapEvent::EraseTile(x, y) => {
				if !TilemapCanvas::is_in_selection(x, y, &self.selection_state) {return Task::none();}

				if let Some(selected_map) = self.map_selection.selected_map &&
					let Some(selected_layer) = self.map_selection.selected_layer {

					self.world.borrow_mut().set_tile(selected_map, selected_layer, x, y, 0);
				}
			},
			TilemapEvent::ToggleRandom => {
				return self.update(Message::Tilemap(TilemapEvent::SetRandom(!self.selection_state.random_enabled)));
			},
			TilemapEvent::SetRandom(value) => {
				self.selection_state.random_enabled = value;

				if value {
					return self.update(Message::Tileset(TilesetEvent::RandomizeSelection));
				}
			},
			TilemapEvent::ToggleSelectionMode => {
				return self.update(Message::Tilemap(TilemapEvent::SetSelectionMode(!self.selection_state.selection_enabled)));
			}
			TilemapEvent::SetSelectionMode(value) => {
				self.selection_state.selection_enabled = value;

				if value {
					return self.update(Message::Tileset(TilesetEvent::ClearTilesetSelection(false)));
				} else {
					return self.update(Message::Tileset(TilesetEvent::UpdateSelection));
				}
			},
			TilemapEvent::SetActiveLayer(id) => {
				if self.map_selection.selected_map.is_none() {
					return Task::none();
				}

				let is_tile_layer;

				{
					let world = self.world.borrow();

					let map = world.get_map(self.map_selection.selected_map.unwrap());

					if map.is_none() {
						return Task::none();
					}

					let layer = map.unwrap().get_layer(id);

					if layer.is_none() {
						return Task::none();
					}

					is_tile_layer = layer.unwrap().is_tile_layer();
					self.map_selection.selected_layer = Some(id);
				}

				if !is_tile_layer {
					return self.update(Message::Tilemap(TilemapEvent::ResetDragSelection));
				}
			},
			TilemapEvent::SetActiveLayerName(name) => {
				if self.map_selection.selected_map.is_none() || self.map_selection.selected_layer.is_none() {
					return Task::none();
				}

				let mut world = self.world.borrow_mut();

				let map = world.get_map_mut(self.map_selection.selected_map.unwrap());

				if map.is_none() {
					return Task::none();
				}

				let layer = map.unwrap().get_layer_mut(self.map_selection.selected_layer.unwrap());

				if layer.is_none() {
					return Task::none();
				}

				let layer = layer.unwrap();

				layer.set_name(name.clone());
			},
			TilemapEvent::SetActiveLayerEnabled(enabled) => {
				if self.map_selection.selected_map.is_none() || self.map_selection.selected_layer.is_none() {
					return Task::none();
				}

				let mut world = self.world.borrow_mut();

				let map = world.get_map_mut(self.map_selection.selected_map.unwrap());

				if map.is_none() {
					return Task::none();
				}

				let layer = map.unwrap().get_layer_mut(self.map_selection.selected_layer.unwrap());

				if layer.is_none() {
					return Task::none();
				}

				let layer = layer.unwrap();

				layer.set_enabled(enabled);
			},
			TilemapEvent::ResetDragSelection => {
				self.selection_state.selection_start_x = None;
				self.selection_state.selection_start_y = None;
				self.selection_state.selection_width = None;
				self.selection_state.selection_height = None;

				self.selection_state.selected_tiles = vec![];
			},
			
			TilemapEvent::SetDragSelection(x, y, width, height) => {
				self.selection_state.selection_start_x = Some(x);
				self.selection_state.selection_start_y = Some(y);
				self.selection_state.selection_width = Some(width);
				self.selection_state.selection_height = Some(height);
			},
			TilemapEvent::PickupSelection => {
				if self.map_selection.selected_map.is_none() || self.map_selection.selected_layer.is_none() {
					return Task::none();
				}

				let mut world = self.world.borrow_mut();

				let map = world.get_map_mut(self.map_selection.selected_map.unwrap());

				if map.is_none() {
					return Task::none();
				}

				let map = map.unwrap();

				let map_width = map.width;
				let map_height = map.height;

				let layer = map.get_layer_mut(self.map_selection.selected_layer.unwrap());

				if layer.is_none() {
					return Task::none();
				}

				if let TileLayer(layer) = layer.unwrap() &&
					let Some(start_x) = self.selection_state.selection_start_x &&
					let Some(start_y) = self.selection_state.selection_start_y &&
					let Some(width) = self.selection_state.selection_width &&
					let Some(height) = self.selection_state.selection_height {

					let mut selection = Vec::with_capacity(width * height);

					for y in start_y..(start_y + height) {
						for x in start_x..(start_x + width) {
							if x >= map_width || y >= map_height {
								selection.push(TileSelectionPoint::new(x - start_x, y - start_y, 0));
								continue;
							}

							let index = y * map_width + x;

							selection.push(TileSelectionPoint::new(x - start_x, y - start_y, layer.data[index]));

							layer.set_tile(index, 0);
						}
					}

					self.selection_state.selected_tiles = selection;
				}
			},
			TilemapEvent::MoveSelection(dx, dy) => {
				if let Some(old_x) = self.selection_state.selection_start_x &&
					let Some(old_y) = self.selection_state.selection_start_y {

					let x = max(old_x as i32 + dx, 0);
					let y = max(old_y as i32 + dy, 0);

					self.selection_state.selection_start_x = Some(x as usize);
					self.selection_state.selection_start_y = Some(y as usize);
				}
			},
		}

		Task::none()
	}
}