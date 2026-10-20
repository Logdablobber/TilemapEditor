use std::collections::HashMap;

use iced::advanced::{Clipboard, clipboard};

use crate::{log, tile_selection::TileSelectionPoint, tilesets::tileset_collection::TilesetCollection};

const DELIM: &str = "`";

pub struct MiniTilesetData {
	name: Box<str>,
	tile_count: usize,
}

pub fn save_tiles(clipboard: &mut dyn Clipboard,
					tiles: &Vec<TileSelectionPoint>,
					tilesets: &TilesetCollection) {
					
					
	let mut res_map: HashMap<Box<str>, Vec<TileSelectionPoint>> = HashMap::new();

	for tile in tiles {
		let tileset = tilesets.get_tileset(tile.tile_id);
		if tileset.is_none() {
			continue;
		}
		let tileset = tileset.unwrap();

		let new_pt = TileSelectionPoint::new(tile.x, tile.y, tile.tile_id - first_guid);

		if let Some(existing_data) = res_map.get_mut(&name) {
			existing_data.push(new_pt);
		} else {
			res_map.insert(name, vec![new_pt]);
		}
	}

	let mut res_string = String::new();

	for (tileset, points) in res_map {
		res_string += DELIM;
		res_string += &tileset;
		res_string += DELIM;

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

pub fn read_tiles(clipboard: &dyn Clipboard) -> HashSet<MiniTilesetData,  {

}