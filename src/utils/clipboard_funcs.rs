use std::collections::HashMap;

use iced::advanced::{ Clipboard, clipboard };

use crate::{
    log,
    log_err,
    tile_selection::TileSelectionPoint,
    tilesets::tileset_collection::TilesetCollection,
};

// TODO: Make this escape characters
const DELIM: &str = "`";
const POINT_DELIM: &str = "~";

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
pub struct MiniTilesetData {
    pub name: Box<str>,
    pub tile_count: usize,
}

pub fn save_tiles(
    clipboard: &mut dyn Clipboard,
    tiles: &Vec<TileSelectionPoint>,
    tilesets: &TilesetCollection
) {
    let mut res_map: HashMap<MiniTilesetData, Vec<TileSelectionPoint>> = HashMap::new();

    for tile in tiles {
        let tileset = tilesets.get_tileset(tile.tile_id);
        if tileset.is_none() {
            continue;
        }
        let tileset = tileset.unwrap();

        let data = MiniTilesetData { name: tileset.name.clone(), tile_count: tileset.count() };

        let new_pt = TileSelectionPoint::new(
            tile.x,
            tile.y,
            tile.tile_id - (tileset.first_guid as u32)
        );

        if let Some(existing_data) = res_map.get_mut(&data) {
            existing_data.push(new_pt);
        } else {
            res_map.insert(data, vec![new_pt]);
        }
    }

    let mut res_strings: Vec<Box<str>> = vec![];

    for (tileset, points) in res_map {
        res_strings.push(tileset.name);
        res_strings.push(tileset.tile_count.to_string().into_boxed_str());

        let mut point_strings = Vec::with_capacity(points.len() * 3);

        for point in points {
            point_strings.push(point.x.to_string().into_boxed_str());
            point_strings.push(point.y.to_string().into_boxed_str());
            point_strings.push(point.tile_id.to_string().into_boxed_str());
        }

        res_strings.push(point_strings.join(POINT_DELIM).into_boxed_str());
    }

    let res_string = res_strings.join(DELIM);

    log!("Wrote {res_string} to clipboard!");

    clipboard.write(clipboard::Kind::Standard, res_string);
}

pub fn read_tiles(
    clipboard: &dyn Clipboard
) -> Option<HashMap<MiniTilesetData, Vec<TileSelectionPoint>>> {
    let data = clipboard.read(clipboard::Kind::Standard);

    if data.is_none() {
        log_err!("Tried loading clipboard, but there was nothing there!");
        return None;
    }

    let data = data.unwrap();

    let mut res = HashMap::new();

    let mut current_tileset = MiniTilesetData {
        name: "".to_string().into_boxed_str(),
        tile_count: 0,
    };
    let mut counter = 0;

    let data_split = data.split(DELIM);

    for item in data_split {
        if counter == 0 {
            current_tileset.name = item.to_owned().into_boxed_str();
            counter = 1;
            continue;
        }

        if counter == 1 {
            let tile_count_maybe = item.parse::<usize>();

            if let Ok(tile_count) = tile_count_maybe {
                current_tileset.tile_count = tile_count;
            } else {
                log_err!("Tried loading clipboard, but failed to parse tile count '{item}'");
                return None;
            }

            counter = 2;
            continue;
        }

        let mut new_points = vec![];

        let point_split = item.split(POINT_DELIM);

        let mut current_x: usize = 0;
        let mut current_y: usize = 0;

        let mut point_counter = 0;

        for item in point_split {
            if point_counter == 0 {
                let x_maybe = item.parse::<usize>();

                if let Ok(x) = x_maybe {
                    current_x = x;
                } else {
                    log_err!("Tried loading clipboard, but failed to parse x value '{item}'");
                    return None;
                }

                point_counter = 1;
                continue;
            }

            if point_counter == 1 {
                let y_maybe = item.parse::<usize>();

                if let Ok(y) = y_maybe {
                    current_y = y;
                } else {
                    log_err!("Tried loading clipboard, but failed to parse y value '{item}'");
                    return None;
                }

                point_counter = 2;
                continue;
            }

            let id_maybe = item.parse::<u32>();

            if let Ok(id) = id_maybe {
                new_points.push(TileSelectionPoint::new(current_x, current_y, id));
            } else {
                log_err!("Tried loading clipboard, but failed to parse id '{item}'");
                return None;
            }

            point_counter = 0;
        }

        if point_counter != 0 {
            log_err!("Tried loading clipboard, but there were incomplete tiles");
            return None;
        }

        if res.insert(current_tileset, new_points).is_some() {
            log_err!("Tried loading clipboard, but there were duplicate tilesets!");
            return None;
        }

        current_tileset = MiniTilesetData { name: "".to_owned().into_boxed_str(), tile_count: 0 };
        counter = 0;
    }

    if counter != 0 {
        log_err!("Tried loading clipboard, but there were incomplete tileset entries");
        return None;
    }

    Some(res)
}
