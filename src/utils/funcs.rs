use std::collections::HashMap;
use std::rc::Rc;

use slint::{ComponentHandle, Image, ToSharedString};
use slint::{Model, ModelRc};

use crate::primatives::point::Point;
use crate::tilesets::tile_collection::{self, TileCollection};
use crate::utils::renderer::Renderer;
use crate::{MainWindow, TileSetCollection};
use crate::SelectItem;

pub struct Funcs {}

impl Funcs {
	pub fn init(window: Rc<MainWindow>) {

		window.on_get_names(move |tilesets| {
			let mut names: Vec<SelectItem> = Vec::with_capacity(tilesets.row_count());

			for i in 0..tilesets.row_count() {
				let tileset = tilesets.row_data(i).expect("Failed to get tileset");
				names.push(SelectItem { label: tileset.text.clone(), value: "".to_shared_string() });
			}

			return ModelRc::from(Rc::new(slint::VecModel::from(names)));
		});

		let window_weak = window.as_weak();

		window.on_bake_tiles(
			move |layer| {
				let window = window_weak.unwrap();

				let tilesets = window.get_tilesets();

				let width = tilesets.get_width();
				let height = tilesets.get_height();

				return Self::build_layer(
					tilesets,
					layer.data,
					layer.width,
					layer.height,
					width,
					height);
			}
		);
	}

	// This will need to get updated when adding animated tiles
	// Maybe render them seperately?
	fn build_layer(tilesets: TileSetCollection, 
					tiles: ModelRc<i32>,
					cols: i32, 
					rows: i32,
					tile_width: i32,
					tile_height: i32) -> Image {

		let mut tile_data: HashMap<i32, TileCollection> = HashMap::new();

		for i in 0..tiles.row_count() {
			let tile_id = tiles.row_data(i).unwrap();

			let tileset_index = tilesets.get_index_first_guid(tile_id);

			if tileset_index.is_none() || tileset_index.unwrap().0 == -1 {
				continue;
			}

			let (tileset_index, first_guid) = tileset_index.unwrap();

			let local_tile_id = tile_id - first_guid;

			let tile_collection = tile_data.get_mut(&tileset_index);

			if tile_collection.is_none() {
				let mut tile_positions: HashMap<u32, Vec<Point>> = HashMap::new();

				tile_positions.insert(local_tile_id as u32, vec![Point::new(i as i32 % cols, i as i32 / rows)]);

				let tileset = tilesets.get_tileset(tileset_index as usize).unwrap();

				let collection = TileCollection {
					image: tileset.Source,
					tile_width: tileset.TileWidth as u32,
					tile_height: tileset.TileHeight as u32,
					columns: tileset.Columns as u32,
					rows: tileset.Rows as u32,
					tiles: tile_positions
				};

				tile_data.insert(tileset_index, collection);
			} else {
				let tile_collection = tile_collection.unwrap();

				let tile_positions: Option<&Vec<Point>> = tile_collection.tiles.get(&(local_tile_id as u32));

				if tile_positions.is_none() {
					tile_collection.tiles.insert(local_tile_id as u32, vec![Point::new(i as i32 % cols, i as i32 / rows)]);
				}
				else {
					tile_collection.tiles.get_mut(&(local_tile_id as u32)).unwrap().push(Point::new(i as i32 % cols, i as i32 / rows));
				}
			}
		}

		let mut tile_data_vec: Vec<&TileCollection> = Vec::with_capacity(tile_data.len());

		for tile_collection in tile_data.values() {
			tile_data_vec.push(tile_collection);
		}

		return Renderer::batch_images(tile_data_vec, 
									(cols * tile_width) as u32, 
									(rows * tile_height) as u32);
	}
}