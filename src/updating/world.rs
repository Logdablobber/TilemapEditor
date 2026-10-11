use std::cmp::max;

use iced::{Task, advanced::widget::operate, widget::Id};

use crate::{Editor, Message, updating::tileset::TilesetEvent, utils::math::clamp_f32, widgets::nav_area};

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

				
			},
			WorldEvent::AddTilemapAt(x, y) => {
				
			},
			WorldEvent::OverThreshold(direction) => {
				self.editing_world = !direction;
				println!("Editing world: {}", self.editing_world);
			}
		}

		Task::none()
	}
}