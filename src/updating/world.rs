use iced::{Point, Rectangle, Size, Task, };

use crate::{Editor, Message, log, log_err, tilemap::tilemap::Tilemap, updating::{state::StateEvent::{self}, tilemap::TilemapEvent, tileset::TilesetEvent}, utils::{extensions::rectangle::overlaps, globals, id}, widgets::tilemap_canvas::ResizeDrag};

#[derive(Debug, Clone)]
pub enum WorldEvent {
	ToggleRandom,
	SetRandom(bool),
	ToggleSelectionMode,
	SetSelectionMode(bool),

	// for when the user scrolls over the zoom threshold
	// this toggles between map & world editing
	OverThreshold(bool), 

	AddTilemap,
	AddTilemapAt(i32, i32),

	SelectMap(u32),
	UpdateMap(ResizeDrag, Point, Size),
}

impl Editor {
	pub fn update_world(&mut self, event: WorldEvent) -> Task<Message> {
	
		match event {
			WorldEvent::ToggleRandom => {
				return self.update(Message::World(WorldEvent::SetRandom(!self.tile_selection.random_enabled)));
			},
			WorldEvent::SetRandom(value) => {
				self.tile_selection.random_enabled = value;

				if value {
					return self.update(Message::Tileset(TilesetEvent::RandomizeSelection));
				}
			},
			WorldEvent::ToggleSelectionMode => {
				return self.update(Message::World(WorldEvent::SetSelectionMode(!self.tile_selection.selection_enabled)));
			},
			WorldEvent::SetSelectionMode(value) => {
				self.tile_selection.selection_enabled = value;

				if value {
					return self.update(Message::Tileset(TilesetEvent::ClearTilesetSelection(false)));
				} else {
					return self.update(Message::Tileset(TilesetEvent::UpdateSelection));
				}
			},
			WorldEvent::AddTilemap => {
				// TODO: Update this

				return self.update(Message::World(WorldEvent::AddTilemapAt(0, 0)));
			},
			WorldEvent::AddTilemapAt(x, y) => {
				let map_id;

				{
					let rect = Rectangle::new(Point::new(x as f32, y as f32), Size::new((globals::DEFAULT_TILE_WIDTH * globals::DEFAULT_MAP_COLS) as f32, (globals::DEFAULT_TILE_HEIGHT * globals::DEFAULT_MAP_ROWS) as f32));

					let mut world = self.world.borrow_mut();

					let map_rects = world.get_map_rects(None);
					if rect.overlaps(map_rects) {
						log_err!("Cannot place map! Overlap occured");
						return Task::none();
					}

					let mut new_map = Tilemap {
						name: "New Map".to_string(),
						id: id::bump_id(),
						layers: vec![],
						x: x,
						y: y,
						cols: globals::DEFAULT_MAP_COLS,
						rows: globals::DEFAULT_MAP_ROWS,
						tile_width: globals::DEFAULT_TILE_WIDTH,
						tile_height: globals::DEFAULT_TILE_HEIGHT,
						properties: vec![],
					};

					map_id = new_map.id;

					new_map.update_layers(world.layer_definitions.clone());

					world.add_map(new_map);
				}
				let task = self.update(Message::State(StateEvent::SaveState));

				return task.chain(self.update(Message::World(WorldEvent::SelectMap(map_id))));
			},
			WorldEvent::OverThreshold(direction) => {
				self.editing_world = !direction;
				log!("Editing world: {}", self.editing_world);
			},
			WorldEvent::SelectMap(id) => {
				let world = self.world.borrow();

				if world.get_map(id).is_some() {
					self.map_selection.selected_map = Some(id);

					// don't reset selected layer bc all maps have the same layers
				}
			},
			WorldEvent::UpdateMap(anchor, new_pos, new_size) => {
				if let Some(selected_map_id) = self.map_selection.selected_map {
					let mut world = self.world.borrow_mut();

					let map_rects = world.get_map_rects(self.map_selection.selected_map);

					let map = world.get_map_mut(selected_map_id).unwrap();

					if Rectangle::new(new_pos, new_size).overlaps(map_rects) {
						log_err!("Couldn't move rect! overlap found");
						return Task::none();
					}

					let delta_pos = Point::new(new_pos.x as i32 - map.x, new_pos.y as i32 - map.y);

					map.update_size(anchor, new_pos, new_size);

					if !matches!(anchor, ResizeDrag::Center | ResizeDrag::None) &&
						let Some(x) = self.tile_selection.selection_start_x &&
						let Some(y) = self.tile_selection.selection_start_y &&
						let Some(width) = self.tile_selection.selection_width &&
						let Some(height) = self.tile_selection.selection_height {

						let x_i32 = x as i32;
						let y_i32 = y as i32;
						let width_i32 = width as i32;
						let height_i32 = height as i32;
						
						if delta_pos.x >= x_i32 + width_i32 || delta_pos.y >= y_i32 + height_i32 {
							drop(world);
							return self.update(Message::Tilemap(TilemapEvent::ResetDragSelection));
						}

						if delta_pos.x > x_i32 { // resizing from the left
							self.tile_selection.trim_left((x_i32 - delta_pos.x) as usize);
							self.tile_selection.selection_start_x = Some(0);
						} else if delta_pos.x != 0 {
							self.tile_selection.selection_start_x = Some(x - delta_pos.x as usize);
						} else { // resizing from the right
							let new_width_i32 = new_size.width as i32;

							if new_width_i32 <= x_i32 {
								drop(world);
								return self.update(Message::Tilemap(TilemapEvent::ResetDragSelection));
							} else if new_width_i32 <= x_i32 + width_i32 {
								self.tile_selection.trim_right((x_i32 + width_i32 - new_width_i32) as usize);
							}
						}

						if delta_pos.y > y_i32 { // resizing from the top
							self.tile_selection.trim_top((y_i32 - delta_pos.y) as usize);
							self.tile_selection.selection_start_y = Some(0);
						} else if delta_pos.y != 0 {
							self.tile_selection.selection_start_y = Some(y - delta_pos.y as usize);
						} else { // resizing from the bottom
							let new_height_i32 = new_size.height as i32;

							if new_height_i32 <= y_i32 {
								drop(world);
								return self.update(Message::Tilemap(TilemapEvent::ResetDragSelection));
							} else if new_height_i32 <= y_i32 + height_i32 {
								self.tile_selection.trim_bottom((y_i32 + height_i32 - new_height_i32) as usize);
							}
						}
					}
				}
			}
		}

		Task::none()
	}
}