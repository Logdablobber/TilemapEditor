use std::cmp::max;

use iced::{Point, Size, Task, };

use crate::{Editor, Message, updating::tileset::TilesetEvent, widgets::tilemap_canvas::ResizeDrag};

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
	AddTilemapAt(usize, usize),

	SelectMap(u32),
	UpdateMap(ResizeDrag, Point, Size),
}

impl Editor {
	pub fn update_world(&mut self, event: WorldEvent) -> Task<Message> {
	
		match event {
			WorldEvent::ToggleRandom => {
				return self.update(Message::World(WorldEvent::SetRandom(!self.selection_state.random_enabled)));
			},
			WorldEvent::SetRandom(value) => {
				self.selection_state.random_enabled = value;

				if value {
					return self.update(Message::Tileset(TilesetEvent::RandomizeSelection));
				}
			},
			WorldEvent::ToggleSelectionMode => {
				return self.update(Message::World(WorldEvent::SetSelectionMode(!self.selection_state.selection_enabled)));
			},
			WorldEvent::SetSelectionMode(value) => {
				self.selection_state.selection_enabled = value;

				if value {
					return self.update(Message::Tileset(TilesetEvent::ClearTilesetSelection(false)));
				} else {
					return self.update(Message::Tileset(TilesetEvent::UpdateSelection));
				}
			},
			WorldEvent::AddTilemap => {

				
			},
			WorldEvent::AddTilemapAt(x, y) => {
				
			},
			WorldEvent::OverThreshold(direction) => {
				self.editing_world = !direction;
				println!("Editing world: {}", self.editing_world);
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

					let tile_width = world.tile_width as f32;
					let tile_height = world.tile_height as f32;

					let map = world.get_map_mut(selected_map_id).unwrap();

					// check overlap

					map.update_size(anchor, new_pos, new_size, Size::new(tile_width, tile_height));

					println!("Updated map!");
				}

				println!("Tried to update map but no map is selected!");
			}
		}

		Task::none()
	}
}