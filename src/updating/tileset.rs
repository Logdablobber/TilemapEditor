use std::cmp::{max, min};
use bitvec::{bitvec, order::Lsb0};
use iced::Point;

use crate::{Editor, Message, tile_selection::TileSelectionPoint, widgets::tileset_canvas::TilesetCanvas};

#[derive(Debug, Clone)]
pub enum TilesetEvent {
	ToggleSidebar,
	ClearTilesetSelection(bool),
	SetTilesetSelection(Point<usize>, bool),
	ToggleTilesetSelection(Point<usize>),
	SetTilesetRect(Point<usize>, Point<usize>, bool),
	SetActiveTileset(u32),
	SetActiveTilesetName(String),
	UpdateSelection,
	RandomizeSelection,
	ResetTileSelection,
}

impl Editor {
	pub fn update_tileset(&mut self, event: TilesetEvent) {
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

				self.update(Message::Tileset(TilesetEvent::UpdateSelection));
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

				self.update(Message::Tileset(TilesetEvent::UpdateSelection));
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

				self.update(Message::Tileset(TilesetEvent::UpdateSelection));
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

				self.update(Message::Tileset(TilesetEvent::UpdateSelection));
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

				self.update(Message::Tileset(TilesetEvent::UpdateSelection));
			},
			TilesetEvent::SetActiveTilesetName(name) => {
				let world = self.world.clone();
				let world = world.borrow();

				let tileset = world.tilesets.get_tileset_by_name(name);

				if let Some(tileset) = tileset {
					self.update(Message::Tileset(TilesetEvent::SetActiveTileset(tileset.id)));
				}
			},
			TilesetEvent::UpdateSelection => {
				TilesetCanvas::update_selection_borders(&mut self.tileset_selection);

				if self.selection_state.selection_enabled {
					self.update(Message::Tileset(TilesetEvent::ResetTileSelection));
					return;
				}

				let cols;
				let rows;
				let first_guid;
				let tileset_id;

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

					cols = tileset.cols as usize;
					rows = tileset.rows as usize;
					first_guid = tileset.first_guid;
					tileset_id = tileset.id;
				}

				if self.tileset_selection.selected_tiles.len() == 0 {
					self.update(Message::Tileset(TilesetEvent::SetActiveTileset(tileset_id)));

					if self.tileset_selection.selected_tiles.len() == 0 {
						self.selection_state.selected_tiles = vec![];
					}
				}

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

						let tile_id = (first_guid + y * cols + x) as u32;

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

				if self.selection_state.random_enabled {
					self.update(Message::Tileset(TilesetEvent::RandomizeSelection));
				}
			},
			TilesetEvent::ResetTileSelection => {
				self.selection_state.selected_tiles = vec![];
			},
			TilesetEvent::RandomizeSelection => {
				let selection_count = self.selection_state.selected_tiles.len();

				if selection_count <= 1 {
					self.selection_state.random_index = 0;
					return;
				}

				self.selection_state.random_index = rand::random_range(0..selection_count);
			},
		}
	}
}