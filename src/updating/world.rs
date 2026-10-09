use std::cmp::max;

use iced::{Task, advanced::widget::operate, widget::Id};

use crate::{Editor, Message, updating::tileset::TilesetEvent, utils::math::clamp_f32, widgets::nav_area::{self, nav_area_operations}};

#[derive(Debug, Clone)]
pub enum WorldEvent {
	ToggleRandom,
	SetRandom(bool),
	ToggleSelectionMode,
	SetSelectionMode(bool),

	AddTilemap,
	AddTilemapAt(usize, usize)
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

				return Task::map(operate(nav_area_operations::get_offset(Id::new("tilemap"))), |offset| {
					let x = if offset.x < 0.0 {0} else {(offset.x / 16.0) as usize};
					let y = if offset.y < 0.0 {0} else {(offset.y / 16.0) as usize};

					Message::World(WorldEvent::AddTilemapAt(x, y))
				})
			},
			WorldEvent::AddTilemapAt(x, y) => {
				
			}
		}

		Task::none()
	}
}