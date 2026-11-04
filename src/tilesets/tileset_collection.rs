use std::path::PathBuf;

use iced::{ Color, Rectangle, Task, Vector, widget::canvas };
use pathdiff::diff_paths;
use serde::{ Deserialize, Serialize };

use crate::{
    Message,
    log,
    log_err,
    tilesets::tileset::{ Tileset, TilesetData },
    utils::{ extensions::vec::reorder, id::ID },
};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct TilesetCollection {
    tilesets: Vec<Tileset>,
}

impl TilesetCollection {
    pub fn new() -> Self {
        Self {
            tilesets: vec![],
        }
    }

    pub fn init_all(&self) -> Task<Message> {
        let mut tasks = Vec::with_capacity(self.tilesets.len());

        for tileset in &self.tilesets {
            tasks.push(tileset.init());
        }

        Task::batch(tasks)
    }

    pub fn get(&self) -> &Vec<Tileset> {
        &self.tilesets
    }

    // returns the index of the tileset containing the tile_id
    // and the first guid of that tileset
    pub fn get_index_first_guid(&self, tile_id: u32) -> Option<(i32, u32)> {
        if tile_id == 0 {
            return Some((-1, 0));
        }

        for i in 0..self.tilesets.len() {
            let tileset = &self.tilesets[i];

            if tileset.first_guid + tileset.count() <= (tile_id as usize) {
                continue;
            }

            return Some((i as i32, tileset.first_guid as u32));
        }

        return None;
    }

    pub fn get_tileset(&self, tile_id: u32) -> Option<&Tileset> {
        if tile_id == 0 {
            return None;
        }

        for i in 0..self.tilesets.len() {
            let tileset = &self.tilesets[i];

            if tileset.first_guid + tileset.count() <= (tile_id as usize) {
                continue;
            }

            return Some(tileset);
        }

        return None;
    }

    pub fn get_tileset_by_id(&self, id: ID) -> Option<&Tileset> {
        self.tilesets.iter().find(|x| x.id == id)
    }

    pub fn get_tileset_name_by_id(&self, id: ID) -> Option<String> {
        self.tilesets
            .iter()
            .find(|x| x.id == id)
            .map(|x| x.name.clone().into_string())
    }

    pub fn get_tileset_by_name(&self, name: String) -> Option<&Tileset> {
        let name = name.into_boxed_str();

        self.tilesets.iter().find(|x| x.name == name)
    }

    // TODO: add support for flags
    pub fn draw_tile(
        &self,
        frame: &mut canvas::Frame,
        tile_guid: u32,
        pos: Vector,
        bounds: &Rectangle
    ) {
        let tileset_data = self.get_index_first_guid(tile_guid);

        if tileset_data.is_none() {
            return;
        }

        let (i, first_guid) = tileset_data.unwrap();

        if i == -1 {
            return;
        }

        let tileset = &self.tilesets[i as usize];

        tileset.draw_tile(frame, tile_guid - first_guid, pos, bounds);
    }

    pub fn get_tile_average(&self, index: u32) -> Result<Option<Color>, &'static str> {
        let tileset_data = self.get_index_first_guid(index);

        if tileset_data.is_none() {
            return Err("index out of range");
        }

        let (i, first_guid) = tileset_data.unwrap();

        if i == -1 {
            return Ok(None);
        }

        let tileset = &self.tilesets[i as usize];

        return Ok(tileset.get_tile_average((index - first_guid) as usize));
    }

    pub fn get_tileset_data(&self) -> Vec<TilesetData> {
        return self.tilesets
            .iter()
            .map(|x| x.into())
            .collect();
    }

    pub fn get_tileset_names(&self) -> Vec<String> {
        return self.tilesets
            .iter()
            .map(|x| x.name.clone().into_string())
            .collect();
    }

    // sets the tilesets and returns the initializer function
    pub fn set_tilesets(&mut self, tilesets: Vec<TilesetData>) -> Task<Message> {
        let mut init_tasks = vec![];

        let mut new_tilesets = Vec::with_capacity(tilesets.len());

        'outer: for tileset_data in tilesets {
            let source_file = tileset_data.source_file.to_owned();

            for tileset in &self.tilesets {
                if tileset.image.source_file == source_file {
                    let tileset = if
                        tileset.tile_width == tileset_data.tile_width &&
                        tileset.tile_height == tileset_data.tile_height
                    {
                        Tileset::with_averages(
                            tileset_data,
                            tileset.image.clone(),
                            tileset.get_averages()
                        )
                    } else {
                        Tileset::with_source(tileset_data, tileset.image.clone())
                    };

                    init_tasks.push(tileset.init());
                    new_tilesets.push(tileset);
                    continue 'outer;
                }
            }

            let tileset = Tileset::new(tileset_data);
            if let Some(tileset) = tileset {
                init_tasks.push(tileset.init());
                new_tilesets.push(tileset);
            } else {
                log_err!("Failed to load tileset: {:?}", source_file);
                return Task::none();
            }
        }

        self.tilesets = new_tilesets;

        let mut index: usize = 0;
        for tileset in &mut self.tilesets {
            tileset.first_guid = index;

            index += tileset.count();
        }

        return Task::batch(init_tasks);
    }

    /**
	this function reorders the tilesets based on the order inputted

	`[2, 0, 1]` would move the first item to the third position, the second item to first position, and so on

	it also returns the new first guids of each tileset, in the original order
	to be used in updating all the tile guids

	returns None if no changes in order have been made
	*/
    pub fn reorder_tilesets(&mut self, order: &Vec<usize>) -> Option<Vec<u32>> {
        if order.len() != self.tilesets.len() {
            panic!("Order length does not match tileset length");
        }

        if order.is_sorted() {
            log!("Order unchanged");
            return None;
        }

        let tileset_count = self.tilesets.len();

        let old_order = self.tilesets.reorder(order);

        let mut new_first_guids = vec![0; tileset_count];

        let mut first_guid = 1;
        for i in 0..tileset_count {
            let tileset = &mut self.tilesets[i];

            tileset.first_guid = first_guid;

            let old_index = old_order[i];
            new_first_guids[old_index] = first_guid as u32;

            first_guid += tileset.count();
        }

        Some(new_first_guids)
    }

    pub fn update_save_file(&mut self, old_path: Option<&PathBuf>, path: &PathBuf) {
        for tileset in &mut self.tilesets {
            let abs_path = if let Some(old_path) = old_path {
                old_path.join(tileset.image.source_file.clone())
            } else {
                tileset.image.source_file.clone()
            };

            tileset.image.source_file = diff_paths(abs_path, path).unwrap();
        }
    }
}
