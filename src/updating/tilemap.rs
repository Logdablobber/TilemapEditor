use std::{cmp::max, sync::{Arc, Mutex}};

use iced::{Task, advanced::widget::operate, widget::Id};

use crate::{Editor, Message, brush::tile_brush::TileBrush, log_err, tile_selection::TileSelectionPoint, tilemap::tilemap_layer::{Layer as _, TilemapLayer}, widgets::{operations::tilemap_operations, property_editor::property::{HasProperties, Property}, tilemap_canvas::TilemapCanvas}};

#[derive(Debug, Clone)]
pub enum TilemapEvent {
	SetTile(usize, usize),
	EraseTile(usize, usize),

	SetActiveLayer(u32),
	SetActiveLayerEnabled(bool),

	ResetDragSelection,
	SetDragSelection(usize, usize, usize, usize),
	PickupSelection,
	MoveSelection(i32, i32),

	SetBrush(Arc<Mutex<dyn TileBrush>>),

	UpdateProperty(u32, Property)
}

impl Editor {
	pub fn update_tilemap(&mut self, event: TilemapEvent) -> Task<Message> {
		match event {
			TilemapEvent::SetTile(x, y) => {
				if let Some(selected_map) = self.map_selection.selected_map &&
					let Some(selected_layer) = self.map_selection.selected_layer {
					
					if self.tile_selection.random_enabled && !self.tile_selection.selection_enabled {
						if self.tile_selection.selected_tiles.len() == 0 {
							return Task::none();
						}

						if !TilemapCanvas::is_in_selection(x, y, &self.tile_selection) {return Task::none();}

						let selection = self.tile_selection.selected_tiles[self.tile_selection.random_index].tile_id;

						self.world.borrow_mut().set_tile(selected_map, selected_layer, x, y, selection);
						return Task::none();
					}
					self.world.borrow_mut().set_tiles(selected_map, selected_layer, x, y, &self.tile_selection);
				}
			},
			TilemapEvent::EraseTile(x, y) => {
				if !TilemapCanvas::is_in_selection(x, y, &self.tile_selection) {return Task::none();}

				if let Some(selected_map) = self.map_selection.selected_map &&
					let Some(selected_layer) = self.map_selection.selected_layer {

					self.world.borrow_mut().set_tile(selected_map, selected_layer, x, y, 0);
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
				self.tile_selection.selection_start_x = None;
				self.tile_selection.selection_start_y = None;
				self.tile_selection.selection_width = None;
				self.tile_selection.selection_height = None;

				self.tile_selection.selected_tiles = vec![];
			},
			TilemapEvent::SetDragSelection(x, y, width, height) => {
				self.tile_selection.selection_start_x = Some(x);
				self.tile_selection.selection_start_y = Some(y);
				self.tile_selection.selection_width = Some(width);
				self.tile_selection.selection_height = Some(height);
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

				let map_width = map.cols;
				let map_height = map.rows;

				let layer = map.get_layer_mut(self.map_selection.selected_layer.unwrap());

				if layer.is_none() {
					return Task::none();
				}

				if let TilemapLayer::TileLayer(layer) = layer.unwrap() &&
					let Some(start_x) = self.tile_selection.selection_start_x &&
					let Some(start_y) = self.tile_selection.selection_start_y &&
					let Some(width) = self.tile_selection.selection_width &&
					let Some(height) = self.tile_selection.selection_height {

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

					self.tile_selection.selected_tiles = selection;
				}
			},
			TilemapEvent::MoveSelection(dx, dy) => {
				if let Some(old_x) = self.tile_selection.selection_start_x &&
					let Some(old_y) = self.tile_selection.selection_start_y {

					let x = max(old_x as i32 + dx, 0);
					let y = max(old_y as i32 + dy, 0);

					self.tile_selection.selection_start_x = Some(x as usize);
					self.tile_selection.selection_start_y = Some(y as usize);
				}
			},
			TilemapEvent::SetBrush(brush) => {
				return operate(tilemap_operations::set_brush(Id::new("tilemap canvas"), brush)).map(|_| Message::None);
			}
			TilemapEvent::UpdateProperty(id, property) => {
				let mut world = self.world.borrow_mut();

				if let Some(map) = world.get_map_mut(id) {
					map.update_property(property);
				} else {
					log_err!("Tried to update map '{id}' but it doesn't exist");
				}
				
			}
		}

		Task::none()
	}
}