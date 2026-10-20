use std::collections::HashMap;

use iced::advanced::{Clipboard, clipboard};

use crate::{log, tile_selection::TileSelectionPoint, tilesets::tileset_collection::TilesetCollection, utils::funcs};

const DELIM: char = '`';

#[derive(Hash, Eq, PartialEq)]
pub struct MiniTilesetData {
	name: Box<str>,
	tile_count: usize,
}

pub fn save_tiles(clipboard: &mut dyn Clipboard,
					tiles: &Vec<TileSelectionPoint>,
					tilesets: &TilesetCollection) {
					
					
	let mut res_map: HashMap<MiniTilesetData, Vec<TileSelectionPoint>> = HashMap::new();

	for tile in tiles {
		let tileset = tilesets.get_tileset(tile.tile_id);
		if tileset.is_none() {
			continue;
		}
		let tileset = tileset.unwrap();

		let data = MiniTilesetData { name: tileset.text.clone(), tile_count: tileset.count() };

		let new_pt = TileSelectionPoint::new(tile.x, tile.y, tile.tile_id - tileset.first_guid as u32);

		if let Some(existing_data) = res_map.get_mut(&data) {
			existing_data.push(new_pt);
		} else {
			res_map.insert(data, vec![new_pt]);
		}
	}

	let mut res_string = String::new();

	for (tileset, points) in res_map {
		res_string += DELIM.to_string().as_str();
		res_string += &tileset.name;
		res_string += DELIM.to_string().as_str();
		unsafe {
			res_string += str::from_utf8_unchecked(&funcs::encode_usize(tileset.tile_count));
		}
		res_string += DELIM.to_string().as_str();

		for point in points {
			unsafe {
				// eh this'll prolly work :p
				res_string += str::from_utf8_unchecked(&point.serialize());
			}
		}
	}

	log!("Wrote {res_string} to clipboard!");

	clipboard.write(clipboard::Kind::Primary, res_string);
}

const SIZE_USIZE: usize = size_of::<usize>();
const SIZE_U32: usize = size_of::<u32>();

pub fn read_tiles(clipboard: &dyn Clipboard) -> Option<HashMap<MiniTilesetData, Vec<TileSelectionPoint>>> {
	let data = clipboard.read(clipboard::Kind::Primary);

	if data.is_none() {
		return None;
	}

	let data = data.unwrap();

	let mut res = HashMap::new();

	let mut current_text: Vec<u8> = vec![];
	let mut current_tileset = MiniTilesetData { name: "".to_string().into_boxed_str(), tile_count: 0 };
	let mut counter = 0;

	for c in data.chars() {
		if c == DELIM {
			if counter == 0 { // tileset name
				unsafe {
					current_tileset.name = String::from_utf8_unchecked(current_text).into_boxed_str();
				}
			} else if counter == 1 { // tile count
				let tile_count_res = funcs::decode_usize(&current_text);

				if let Ok(tile_count) = tile_count_res {
					current_tileset.tile_count = tile_count;
				} else {
					return None;
				}
			} else {
				let chunks = current_text.chunks(SIZE_USIZE * 2 + SIZE_U32);

				let mut tiles = Vec::with_capacity(chunks.len());

				for chunk in chunks {
					let tile = TileSelectionPoint::deserialize(chunk);

					tiles.push(tile);
				}

				res.insert(current_tileset, tiles);

				current_tileset = MiniTilesetData { name: "".to_string().into_boxed_str(), tile_count: 0 };
			}

			current_text = vec![];
			counter = (counter + 1) % 3;
			continue;
		}

		current_text.push(c as u8);
	}

	Some(res)
}