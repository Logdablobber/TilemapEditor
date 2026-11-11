use std::{ cmp::{ max, min }, collections::HashMap };
use bitvec::{ bitvec, order::Lsb0 };
use iced::{ Point, Task, advanced::widget::operate, widget::Id };

use crate::{
    Editor, Message, log, log_err, tile_selection::TileSelectionPoint, tilesets::tileset::TilesetData, utils::{ clipboard_funcs::MiniTilesetData, id::ID }, widgets::{
        dialogs::tileset_binding_dialog::TilesetBindingDialog,
        operations::tilemap_operations,
        tileset::tileset_canvas::TilesetCanvas,
    },
};

#[derive(Debug, Clone)]
pub enum TilesetEvent {
    ToggleSidebar,

    ClearTilesetSelection(bool),
    SetTilesetSelection(Point<usize>, bool),
    ToggleTilesetSelection(Point<usize>),

    SetTilesetRect(Point<usize>, Point<usize>, bool),

    SetActiveTileset(ID),
    SetActiveTilesetName(String),

    UpdateSelection,
    RandomizeSelection,
    ResetTileSelection,

    LoadTiles(HashMap<MiniTilesetData, Vec<TileSelectionPoint>>),
    FinishLoadingTiles(HashMap<TilesetData, Vec<TileSelectionPoint>>),
}

impl Editor {
    pub fn update_tileset(&mut self, event: TilesetEvent) -> Task<Message> {
        match event {
            TilesetEvent::ToggleSidebar => {
                self.toggle_sidebar();
            }
            TilesetEvent::ClearTilesetSelection(suppress_update) => {
                for row in &mut self.tileset_selection.selected_tiles {
                    for i in 0..row.len() {
                        row.set(i, false);
                    }
                }

                if suppress_update {
                    return Task::none();
                }

                return self.update(Message::Tileset(TilesetEvent::UpdateSelection));
            }
            TilesetEvent::SetTilesetSelection(selection, value) => {
                let mut task = self.update(
                    Message::Tileset(TilesetEvent::ClearTilesetSelection(true))
                );

                let mut rows = self.tileset_selection.selected_tiles.len();
                if rows == 0 {
                    // if the map is empty, try reinitalizing it
                    task = task.chain(
                        self.update(
                            Message::Tileset(
                                TilesetEvent::SetActiveTileset(
                                    self.tileset_selection.selected_tileset
                                )
                            )
                        )
                    );

                    rows = self.tileset_selection.selected_tiles.len();

                    // if it's still empty, then fuck off
                    if rows == 0 {
                        return task;
                    }
                }
                let cols = self.tileset_selection.selected_tiles[0].len();

                if selection.x >= cols || selection.y >= rows {
                    return task;
                }

                self.tileset_selection.selected_tiles[selection.y].set(selection.x, value);
				log!("{:?}", self.tileset_selection.selected_tiles);

                return task.chain(self.update(Message::Tileset(TilesetEvent::UpdateSelection)));
            }
            TilesetEvent::ToggleTilesetSelection(selection) => {
                let mut task = Task::none();

                let mut rows = self.tileset_selection.selected_tiles.len();
                if rows == 0 {
                    // if the map is empty, try reinitalizing it
                    task = task.chain(
                        self.update(
                            Message::Tileset(
                                TilesetEvent::SetActiveTileset(
                                    self.tileset_selection.selected_tileset
                                )
                            )
                        )
                    );

                    rows = self.tileset_selection.selected_tiles.len();

                    // if it's still empty, then fuck off
                    if rows == 0 {
                        return task;
                    }
                }
                let cols = self.tileset_selection.selected_tiles[0].len();

                if selection.x >= cols || selection.y >= rows {
                    return task;
                }

                let value = self.tileset_selection.selected_tiles[selection.y][selection.x];
                self.tileset_selection.selected_tiles[selection.y].set(selection.x, !value);

                return task.chain(self.update(Message::Tileset(TilesetEvent::UpdateSelection)));
            }
            TilesetEvent::SetTilesetRect(start, end, value) => {
                let mut task = Task::none();

                let mut rows = self.tileset_selection.selected_tiles.len();
                if rows == 0 {
                    // if the map is empty, try reinitalizing it
                    task = task.chain(
                        self.update(
                            Message::Tileset(
                                TilesetEvent::SetActiveTileset(
                                    self.tileset_selection.selected_tileset
                                )
                            )
                        )
                    );

                    rows = self.tileset_selection.selected_tiles.len();

                    // if it's still empty, then fuck off
                    if rows == 0 {
                        return task;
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

                return task.chain(self.update(Message::Tileset(TilesetEvent::UpdateSelection)));
            }
            TilesetEvent::SetActiveTileset(id) => {
                let world = self.world.clone();
                let world = world.borrow();

                let tileset = world.tilesets.get_tileset_by_id(id);

                if tileset.is_none() {
                    log_err!("Tileset with id {} does not exist", id);
                    return Task::none();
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

                return self.update(Message::Tileset(TilesetEvent::UpdateSelection));
            }
            TilesetEvent::SetActiveTilesetName(name) => {
                let world = self.world.clone();
                let world = world.borrow();

                let tileset = world.tilesets.get_tileset_by_name(name);

                if let Some(tileset) = tileset {
                    return self.update(
                        Message::Tileset(TilesetEvent::SetActiveTileset(tileset.id))
                    );
                }
            }
            TilesetEvent::UpdateSelection => {
                TilesetCanvas::update_selection_borders(&mut self.tileset_selection);

                if self.tile_selection.selection_enabled {
                    return self.update(Message::Tileset(TilesetEvent::ResetTileSelection));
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
                    let tileset = world.tilesets.get_tileset_by_id(
                        self.tileset_selection.selected_tileset
                    );

                    if tileset.is_none() {
                        return Task::none();
                    }

                    let tileset = tileset.unwrap();

                    cols = tileset.cols as usize;
                    rows = tileset.rows as usize;
                    first_guid = tileset.first_guid;
                    tileset_id = tileset.id;
                }

                let mut task = Task::none();

                if self.tileset_selection.selected_tiles.len() == 0 {
                    task = task.chain(
                        self.update(Message::Tileset(TilesetEvent::SetActiveTileset(tileset_id)))
                    );

                    if self.tileset_selection.selected_tiles.len() == 0 {
                        self.tile_selection.selected_tiles = vec![];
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

                selection = selection
                    .iter()
                    .map(|pt| {
                        TileSelectionPoint {
                            x: pt.x - left,
                            y: pt.y - top,
                            tile_id: pt.tile_id,
                        }
                    })
                    .collect();

                self.tile_selection.selected_tiles = selection;

                if self.tile_selection.random_enabled {
                    task = task.chain(
                        self.update(Message::Tileset(TilesetEvent::RandomizeSelection))
                    );
                }

                return task;
            }
            TilesetEvent::ResetTileSelection => {
                self.tile_selection.selected_tiles = vec![];
            }
            TilesetEvent::RandomizeSelection => {
                let selection_count = self.tile_selection.selected_tiles.len();

                if selection_count <= 1 {
                    self.tile_selection.random_index = 0;
                    return Task::none();
                }

                self.tile_selection.random_index = rand::random_range(0..selection_count);
            }
            TilesetEvent::LoadTiles(tile_selection) => {
                let world = self.world.borrow();

                let mut new_selection = vec![];
                let mut width = 1_usize;
                let mut height = 1_usize;

                let mut tilesets_to_bind = HashMap::new();

                for (tileset_data, tiles) in tile_selection {
                    let tileset_maybe = world.tilesets.get_tileset_by_name(
                        tileset_data.name.to_owned().into_string()
                    );
                    let mut tileset = None;

                    if let Some(existing_tileset) = tileset_maybe {
                        tileset = Some(existing_tileset);
                    } else {
                        if !tilesets_to_bind.contains_key(&tileset_data) {
                            tilesets_to_bind.insert(tileset_data.clone(), vec![]);
                        }
                    }

                    for tile in tiles {
                        if tile.x >= width {
                            width = tile.x + 1;
                        }

                        if tile.y >= height {
                            height = tile.y + 1;
                        }

                        if let Some(tileset) = tileset {
                            new_selection.push(
                                TileSelectionPoint::new(
                                    tile.x,
                                    tile.y,
                                    tile.tile_id + (tileset.first_guid as u32)
                                )
                            );
                        } else {
                            tilesets_to_bind.get_mut(&tileset_data).unwrap().push(tile);
                        }
                    }
                }

                if tilesets_to_bind.len() != 0 {
                    self.copy_buffer = new_selection;

                    let tileset_len = tilesets_to_bind.len();

                    self.current_dialog = Some(
                        Box::new(TilesetBindingDialog {
                            tilesets_to_bind: tilesets_to_bind,
                            bound_tilesets: vec![None; tileset_len],
                            existing_tilesets: world.tilesets
                                .get()
                                .iter()
                                .map(|item| item.into())
                                .collect(),
                        })
                    );

                    return Task::none();
                }

                self.tile_selection.selected_tiles = new_selection;
                self.tile_selection.selection_width = Some(width);
                self.tile_selection.selection_height = Some(height);

                if
                    self.tile_selection.selection_start_x.is_none() ||
                    self.tile_selection.selection_start_y.is_none()
                {
                    self.tile_selection.selection_start_x = Some(0);
                    self.tile_selection.selection_start_y = Some(0);
                }

                self.tile_selection.selection_enabled = true;

                return operate(tilemap_operations::start_dragging(Id::new("tilemap canvas"))).map(
                    |_| Message::None
                );
            }
            TilesetEvent::FinishLoadingTiles(tile_bindings) => {
                let mut new_selection = Vec::with_capacity(self.copy_buffer.len());

                let cached = &self.copy_buffer;

                let mut width = 1_usize;
                let mut height = 1_usize;

                let world = self.world.borrow_mut();

                for tile in cached {
                    if tile.x >= width {
                        width = tile.x + 1;
                    }

                    if tile.y >= height {
                        height = tile.y + 1;
                    }

                    new_selection.push(tile.clone());
                }

                for (tileset_data, tiles) in tile_bindings {
                    let tileset = &world.tilesets.get_tileset_by_name(tileset_data.name).unwrap();

                    for tile in tiles {
                        let tile_id = tile.tile_id + (tileset.first_guid as u32);

                        if tile.x >= width {
                            width = tile.x + 1;
                        }

                        if tile.y >= height {
                            height = tile.y + 1;
                        }

                        new_selection.push(TileSelectionPoint::new(tile.x, tile.y, tile_id));
                    }
                }

                self.copy_buffer = vec![];
                self.tile_selection.selected_tiles = new_selection;
                self.tile_selection.selection_width = Some(width);
                self.tile_selection.selection_height = Some(height);

                if
                    self.tile_selection.selection_start_x.is_none() ||
                    self.tile_selection.selection_start_y.is_none()
                {
                    self.tile_selection.selection_start_x = Some(0);
                    self.tile_selection.selection_start_y = Some(0);
                }

                self.tile_selection.selection_enabled = true;

                return operate(tilemap_operations::start_dragging(Id::new("tilemap canvas"))).map(
                    |_| Message::None
                );
            }
        }

        Task::none()
    }
}
