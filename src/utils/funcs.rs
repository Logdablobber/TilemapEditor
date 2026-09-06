use std::collections::HashMap;
use std::ops::{BitAndAssign, BitOr, BitXorAssign, Not};
use std::rc::Rc;

use bitvec::prelude::*;
use slint::{ComponentHandle, Image, LogicalPosition, ToSharedString, VecModel};
use slint::{Model, ModelRc};

use crate::primatives::point::Point;
use crate::tilesets::tile_collection::TileCollection;
use crate::utils::renderer::Renderer;
use crate::{Functions, LineData, MainWindow, TileSetCollection};
use crate::SelectItem;

pub struct Funcs {}

impl Funcs {
	pub fn init(window: Rc<MainWindow>, functions: &mut Functions) {

		functions.on_get_names(move |tilesets| {
			let mut names: Vec<SelectItem> = Vec::with_capacity(tilesets.row_count());

			for i in 0..tilesets.row_count() {
				let tileset = tilesets.row_data(i).expect("Failed to get tileset");
				names.push(SelectItem { label: tileset.text.clone(), value: "".to_shared_string() });
			}

			return ModelRc::from(Rc::new(slint::VecModel::from(names)));
		});

		let window_weak = window.as_weak();

		functions.on_bake_tiles(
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

		functions.on_get_selection_borders(|data| {
			return Self::get_all_selection_borders(data);
		});

		functions.on_generate_2d_bool_array(|width, height, default| {
			let mut res: Vec<ModelRc<bool>> = Vec::with_capacity(height as usize);

			for _ in 0..height {
				let row = vec![default; width as usize];

				res.push(ModelRc::from(Rc::new(VecModel::from(row))));
			}

			return ModelRc::from(Rc::new(VecModel::from(res)));
		});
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

			if let Some(tile_collection) = tile_collection {
				let tile_positions: Option<&Vec<Point>> = tile_collection.tiles.get(&(local_tile_id as u32));

				if tile_positions.is_none() {
					tile_collection.tiles.insert(local_tile_id as u32, vec![Point::new(i as i32 % cols, i as i32 / rows)]);
				}
				else {
					tile_collection.tiles.get_mut(&(local_tile_id as u32)).unwrap().push(Point::new(i as i32 % cols, i as i32 / rows));
				}
			} else {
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

	// this uses the greedy meshing bitwise algorithm to get the borders 
	// the result will have 2 additional rows and columns as the outside edges
	fn get_all_selection_borders(selection: ModelRc<ModelRc<bool>>) -> ModelRc<LineData> {
		let mut selection_data = Self::model_to_border_vecs(selection);

		let mut borders = Self::get_selection_borders(&mut selection_data[0], false); // this one should be horizontal
		borders.extend(Self::get_selection_borders(&mut selection_data[1], true)); // this one should be vertical

		return ModelRc::from(Rc::new(VecModel::from(borders)));
	}

	// this edits the data array in place
	// so as to not allocate an additional array
	// optimization!
	fn get_selection_borders(data: &mut Vec<BitVec<u8>>, rotate: bool) -> Vec<LineData> {
		let rows = data.len();
		let cols = data[0].len();

		for i in 0..rows {
			let mut left_row = data[i].clone();
			let mut right_row = data[i].clone();

			left_row.shift_end(1);
			let mut left_row = left_row.not();
			left_row.bitand_assign(&data[i]);

			right_row.shift_start(1);
			let mut right_row = right_row.not();
			right_row.bitand_assign(&data[i]);
			right_row.shift_end(1);

			data[i] = left_row.bitor(right_row);
		}

		// generate the LineData now
		let mut res: Vec<LineData> = vec![];

		for i in 0..cols {
			for j in 0..rows {
				// if there isn't a border here, skip
				if !data[j][i] {
					continue;
				}

				let start = if 
				rotate {LogicalPosition::new(j as f32, i as f32)} else {LogicalPosition::new(i as f32, j as f32)};

				if j == rows - 1 { 
					res.push(LineData {
						start: start,
						end: if rotate {LogicalPosition::new((j + 1) as f32, i as f32)} else {LogicalPosition::new(i as f32, (j + 1) as f32)}
					});
				}

				let mut line_len = 1;

				for k in (j + 1)..rows {

					if !data[k][i] {
						break;
					}

					line_len += 1;
					// set it to false so it isn't re-iterated upon
					data[k].set(i, false);
				}

				let end = if rotate {LogicalPosition::new((j + line_len) as f32, i as f32)} else {LogicalPosition::new(i as f32, (j + line_len) as f32)};

				res.push(LineData {
					start: start,
					end: end,
				});
			}
		}

		return res;
	}

	fn model_to_border_vecs(data: ModelRc<ModelRc<bool>>) -> [Vec<BitVec<u8>>; 2] {
		let rows = data.row_count();
		let cols = data.row_data(0).unwrap().row_count();

		let width = cols + 2;
		let height = rows + 2;

		let mut horizontal: Vec<BitVec<u8>> = Vec::with_capacity(height);
		let mut vertical: Vec<BitVec<u8>> = Vec::with_capacity(width);

		// Lsb0 is Least Significant Bit first
		horizontal.push(bitvec![u8, Lsb0; 0; width]);
		vertical.push(bitvec![u8, Lsb0; 0; height]);

		for y in 0..rows {
			let row = horizontal.push_mut(bitvec![u8, Lsb0; 0; width]);
			let row_data = data.row_data(y).unwrap();

			for x in 0..cols {
				let cell_data = row_data.row_data(x).unwrap();

				// if y is 0, then you need to add a new column to the vertical data
				// otherwise, you can just get the existing column
				// push_mut is pretty neat, I like it
				// I feel like an AI model with the amount of comments I'm writing
				// I'm not an AI, I swear. I just want to remember what the fuck my code does in 2 weeks from now
				let col = if y == 0 {vertical.push_mut(bitvec!(u8, Lsb0; 0; height))} else {&mut vertical[x + 1]};

				// all of the values are offset by one bc of the outside edges
				col.set(y + 1, cell_data);
				row.set(x + 1, cell_data);
			}
		}

		horizontal.push(bitvec![u8, Lsb0; 0; width]);
		vertical.push(bitvec![u8, Lsb0; 0; height]);
	
		return [horizontal, vertical];
	}
}