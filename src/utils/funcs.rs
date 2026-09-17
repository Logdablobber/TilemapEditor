use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Write;
use std::ops::{BitAndAssign, BitOr, Not};
use std::rc::Rc;

use std::cmp::{min, max};

use bitvec::prelude::*;
use include_assets::NamedArchive;
use rfd::FileDialog;
use slint::{ComponentHandle, Image, LogicalPosition, ToSharedString, VecModel};
use slint::{Model, ModelRc};
use tiny_skia::Pixmap;

use crate::primatives::point::Point;
use crate::serialization::serializable_layer::SerializableLayer::{SerializableObjectLayer, SerializableTileLayer};
use crate::serialization::serializable_world::SerializableWorld;
use crate::serialization::tilemap_serializer::TilemapSerializer;
use crate::states::state_manager::StateManager;
use crate::tilesets::tile_collection::TileCollection;
use crate::utils::renderer::Renderer;
use crate::{Functions, LineData, MainWindow, SelectionPoint, TileDiff, TileLayer, TileSet, TileSetCollection};
use crate::SelectItem;

pub struct Funcs {}

impl Funcs {
	pub fn init(window: Rc<MainWindow>, archive: Rc<NamedArchive>) {

		/*let functions = window.global::<Functions>();	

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
			move |layer, background| {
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
					height,
					tiny_skia::Color::from_rgba8(background.red(), background.green(), background.blue(), background.alpha()));
			}
		);

		functions.on_get_selection_borders(|data| {
			return Self::get_all_selection_borders(data);
		});

		functions.on_generate_2d_bool_array(|width, height, default| {
			return Self::generate_2d_bool_array(width as usize, height as usize, default);
		});

		functions.on_convert_selection_to_points(|selection, first_guid| {
			let height = selection.row_count();
			let width = selection.row_data(0).unwrap().row_count();

			let width_i32 = width as i32;

			// position and tile_id
			let mut points: Vec<SelectionPoint> = vec![];
			let mut min_x = i32::MAX;
			let mut min_y = i32::MAX;

			for y in 0..height {
				let row = selection.row_data(y).unwrap();

				let y_i32 = y as i32;

				for x in 0..width {
					if !row.row_data(x).unwrap() {
						continue;
					}

					let x_i32 = x as i32;

					points.push(SelectionPoint {
						x: x_i32,
						y: y_i32,
						set_id: y_i32 * width_i32 + x_i32 + first_guid,
					});

					if x_i32 < min_x {
						min_x = x_i32;
					}

					if y_i32 < min_y {
						min_y = y_i32;
					}
				}
			}

			// offset all points by the minimum
			// this will allow the mouse to be at the top left of the selection
			for point in &mut points {
				point.x -= min_x;
				point.y -= min_y;
			}

			return ModelRc::from(Rc::new(VecModel::from(points)));
		});

		let window_weak_2 = window.as_weak();
		// edits the layer in place, but only if apply is true
		// otherwise it's for drawing the preview onto the layer
		functions.on_draw_selection(move |base_layer, bounds, layer, selection, left, top, apply| {
			let tilesets = window_weak_2.unwrap().get_tilesets();

			let width = tilesets.get_width();
			let height = tilesets.get_height();

			let cols = layer.width;
			let rows = layer.height;

			let selection: Vec<SelectionPoint> = selection.iter().filter_map(|pt| {
				
					let x = pt.x + left;
					let y = pt.y + top;

					// don't draw elements not inside the bounds/layer
					if (bounds.left != -1 && (x < bounds.left || x >= bounds.right || y < bounds.top || y >= bounds.bottom)) ||
						(x < 0 || x >= layer.width || y < 0 || y >= layer.height) {
						return None;
					}

					Some(SelectionPoint {x: x, y: y, set_id: pt.set_id})
				}
			).collect();

			if apply {Self::set_tiles(&layer, &selection);}

			return Self::build_differences(tilesets, base_layer, selection, cols, rows, width, height);
		});

		let window_weak_3 = window.as_weak();
		// ignore diffs fills the entire area, regardless of tile ids
		functions.on_fill(move |base_layer, bounds, layer, selection, left, top, ignore_diffs| {
			let window = window_weak_3.unwrap();

			let start_point = Point::new(left, top);

			let mut selections = HashSet::from([start_point]);

			if ignore_diffs {
				let start_y = max(bounds.top, 0);
				let end_y = if bounds.bottom == -1 {layer.height} else {min(bounds.bottom, layer.height)};

				let start_x = max(bounds.left, 0);
				let end_x = if bounds.right == -1 {layer.width} else {min(bounds.right, layer.width)};

				for y in start_y..end_y {
					for x in start_x..end_x {
						selections.insert(Point::new(x, y));
					}
				}
			}
			else {
				loop {
					let mut made_change = false;

					// TODO: optimize this
					let points_to_check: Vec<Point> = selections.iter().cloned().collect();
					for point in points_to_check {
						for pt in &[point.above(), point.below(), point.left(), point.right()] {

							if bounds.left != -1 && (pt.x < bounds.left || pt.x >= bounds.right || pt.y < bounds.top || pt.y >= bounds.bottom) {
								continue;
							}

							// this returns -1 when the tile is outside the borders
							let tile = layer.get_tile(pt.x, pt.y);

							if layer.get_tile(point.x, point.y) != tile || tile == -1 {
								continue;
							}

							if selections.insert(pt.clone()) { made_change = true; }
						}
					}

					if !made_change {
						break;
					}
				}
			}

			let tilesets = window.get_tilesets();

			let width = tilesets.get_width();
			let height = tilesets.get_height();

			let cols = layer.width;
			let rows = layer.height;

			let id_count = selection.row_count();

			let selection: Vec<SelectionPoint> = selections.iter().map(|pt| 
				SelectionPoint {
					x: pt.x, 
					y: pt.y, 
					set_id: selection.row_data(rand::random_range(0..id_count)).unwrap().set_id
				}
			).collect();

			Self::set_tiles(&layer, &selection);

			return Self::build_differences(tilesets, base_layer, selection, cols, rows, width, height);
		});

		functions.on_copy_selection(|bounds, layer| {
			let mut selection: Vec<SelectionPoint> = Vec::with_capacity(((bounds.bottom - bounds.top).abs() * (bounds.right - bounds.left).abs()) as usize);

			for y in bounds.top..bounds.bottom {
				if y < 0 {
					continue;
				}

				if y >= layer.height {
					break;
				}

				for x in bounds.left..bounds.right {
					if x < 0 {
						continue;
					}

					if x >= layer.width {
						break;
					}

					let pt = SelectionPoint {
						x: x - bounds.left,
						y: y - bounds.top,
						set_id: layer.data.row_data((y * layer.width + x) as usize).unwrap(),
					};

					selection.push(pt);
				}
			}

			return ModelRc::from(Rc::new(VecModel::from(selection)));
		});

		functions.on_selection_points_to_layer(|points| {
			if points.row_count() == 0 {
				return TileLayer { data: ModelRc::default(), id: -1, height: 0, name: "Preview".to_shared_string(), width: 0 };
			}

			let mut width = 0;
			let mut height = 0;
		
			for point in points.clone().iter() {
				if point.x >= width {
					width = point.x + 1;
				}

				if point.y >= height {
					height = point.y + 1;
				}
			}

			let mut data: Vec<i32> = vec![0; (width * height) as usize];

			for point in points.clone().iter() {
				let index = point.y * width + point.x;

				data[index as usize] = point.set_id;
			}

			return TileLayer {
				name: "Preview".to_shared_string(),
				id: -1,
				data: ModelRc::from(Rc::new(VecModel::from(data))),
				width: width,
				height: height,
			};
		});

		// right and bottom are inclusive
		functions.on_set_2d_bool_rect(|data, left, top, right, bottom, value| {
			let width = data.row_data(0).unwrap().row_count();
			let height = data.row_count();

			// swap the edges if they are in the wrong order
			let (right, left) = if right < left {(left, right)} else {(right, left)};
			let (bottom, top) = if bottom < top {(top, bottom)} else {(bottom, top)};

			let l = left as usize;
			let t = top as usize;
			let r = right as usize;
			let b = bottom as usize;

			// if the entire area inside the rectangle
			if left <= 0 && top <= 0 && r + 1 >= width && b + 1 >= height {
				return Self::generate_2d_bool_array(width, height, value);
			}
			
			let mut res: Vec<ModelRc<bool>> = Vec::with_capacity(height);

			for y in 0..height {
				let row = data.row_data(y).unwrap();
				let mut res_row = Vec::with_capacity(width);

				for x in 0..width {
					let data = row.row_data(x).unwrap();

					if data == value {
						res_row.push(data);
						continue;
					}

					let inside_rect = x >= l && x <= r && y >= t && y <= b;

					if inside_rect {
						res_row.push(value);
						continue;
					}

					res_row.push(data);
				}

				res.push(ModelRc::from(Rc::new(VecModel::from(res_row))));
			}

			return ModelRc::from(Rc::new(VecModel::from(res)));
		});
	
		// generates a random number in the range [min, max)
		functions.on_randint(|min, max| {
			if max - 1 <= min {
				return min;
			}

			return rand::random_range(min..max);
		});

		let main_window_weak2 = window.as_weak();

		functions.on_serialize(move || {
			let main_window = main_window_weak2.unwrap();

			let file = FileDialog::new()
													.add_filter("Tilemap", &[".etm"])
													.save_file();

			if let Some(save_file) = file {
				let json = TilemapSerializer::serialize(main_window).expect("Failed to serialize");

				let mut file = File::create(save_file).expect("Couldn't open file");

				let _ = file.write_all(&json.into_bytes());
				println!("Saved!");
			}
		});

		let main_window_weak3 = window.as_weak();
		functions.on_deserialize(move || {
			let main_window = main_window_weak3.unwrap();

			let file = FileDialog::new()
											.add_filter("Tilemap", &[".etm"])
											.pick_file();

			if let Some(load_file) = file {
				let world = TilemapSerializer::deserialize(load_file.to_str().unwrap()).unwrap();

				Self::load_world(archive.clone(), main_window, world);
			}
		});

		Self::init_state_manager(window.clone(), &functions);*/
	}

	fn init_state_manager(window: Rc<MainWindow>, functions: &Functions) {
		let state_manager = Rc::new(RefCell::new(StateManager::new(100)));

		let window_weak = window.as_weak();
		let state_manager1 = state_manager.clone();
		functions.on_save_state(move || {
			state_manager1.borrow_mut().save_state(window_weak.unwrap());
		});

		let window_weak1 = window.as_weak();
		let state_manager2 = state_manager.clone();
		functions.on_undo(move || {
			state_manager2.borrow_mut().revert_state(window_weak1.unwrap());
		});

		let window_weak2 = window.as_weak();
		let state_manager3 = state_manager.clone();
		functions.on_redo(move || {
			state_manager3.borrow_mut().redo_state(window_weak2.unwrap());
		});
	}

	fn generate_2d_bool_array(width: usize, height: usize, value: bool) -> ModelRc<ModelRc<bool>> {
		let mut res: Vec<ModelRc<bool>> = Vec::with_capacity(height);

		for _ in 0..height {
			res.push(ModelRc::from(Rc::new(VecModel::from(vec![value; width]))));
		}

		return ModelRc::from(Rc::new(VecModel::from(res)));
	}

	fn set_tiles(layer: &TileLayer,
				selections: &Vec<SelectionPoint>) {

		let cols = layer.width;
		let rows = layer.height;

		for item in selections {
			let col = item.x;
			let row = item.y;

			if col >= cols {
				continue;
			}

			if row >= rows {
				break;
			}

			let index = row * layer.width + col;

			layer.data.set_row_data(index as usize, item.set_id);
		}			
	}

	// This will need to get updated when adding animated tiles
	// Maybe render them seperately?
	pub fn build_layer(tilesets: TileSetCollection, 
					tiles: Vec<i32>,
					cols: i32, 
					rows: i32,
					tile_width: i32,
					tile_height: i32,
					background: tiny_skia::Color) -> Pixmap {

		let mut tile_data: HashMap<i32, TileCollection> = HashMap::new();

		for i in 0..tiles.len() {
			let tile_id = tiles[i];

			Self::insert_tile(&mut tile_data, &tilesets, tile_id, i as i32, cols);
		}

		return Renderer::batch_images(tile_data.values().collect(), 
									(cols * tile_width) as u32, 
									(rows * tile_height) as u32,
									background,
									None);
	}

	fn build_differences(tilesets: TileSetCollection,
						baked_layer: Image,
						tile_diffs: Vec<SelectionPoint>,
						cols: i32, 
						rows: i32,
						tile_width: i32,
						tile_height: i32) -> Pixmap {
						
		let mut tile_data: HashMap<i32, TileCollection> = HashMap::new();

		for diff in tile_diffs {

			if diff.y < 0 || diff.y >= rows || diff.x < 0 || diff.x >= cols {
				continue;
			}

			let i = diff.y * cols + diff.x;

			Self::insert_tile(&mut tile_data, &tilesets, diff.set_id, i as i32, cols);
		}

		return Renderer::batch_images(tile_data.values().collect(), 
									(cols * tile_width) as u32, 
									(rows * tile_height) as u32,
									tiny_skia::Color::TRANSPARENT, // this gets ignored when base image exists
									Some(baked_layer));
	}

	fn insert_tile(tile_data: &mut HashMap<i32, TileCollection>, 
					tilesets: &TileSetCollection, 
					tile_id: i32,
					tile_index: i32,
					cols: i32) {

		let tileset_index = tilesets.get_index_first_guid(tile_id);

		if tileset_index.is_none() {
			return;
		}

		let (tileset_index, first_guid) = tileset_index.unwrap();

		let local_tile_id = (tile_id - first_guid) as u32;
		let tile_pos = Point::new(tile_index % cols, tile_index / cols);

		let tile_collection = tile_data.get_mut(&tileset_index);

		if let Some(tile_collection) = tile_collection {
			let tile_positions: Option<&Vec<Point>> = tile_collection.tiles.get(&local_tile_id);

			if tile_positions.is_none() {
				tile_collection.tiles.insert(local_tile_id, vec![tile_pos]);
			}
			else {
				tile_collection.tiles.get_mut(&local_tile_id).unwrap().push(tile_pos);
			}
		} else {
			let mut tile_positions: HashMap<u32, Vec<Point>> = HashMap::new();

			tile_positions.insert(local_tile_id, vec![tile_pos]);

			let tileset = tilesets.get_tileset(tileset_index).unwrap();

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
	
	fn load_world(archive: Rc<NamedArchive>, main_window: MainWindow, world: SerializableWorld) {
		let mut tilesets: Vec<TileSet> = Vec::with_capacity(world.tilesets.len());

		for tileset in world.tilesets {
			tilesets.push(tileset.to_nonserializable(archive.clone()));
		}

		let tileset_collection = TileSetCollection::new(tilesets);

		main_window.set_tilesets(tileset_collection);

		let mut layers: Vec<TileLayer> = Vec::with_capacity(world.tilemaps[0].layers.len());

		for layer in world.tilemaps[0].layers.iter() {
			match layer {
				SerializableTileLayer(tile_layer) => layers.push(tile_layer.to_nonserializable()),
				SerializableObjectLayer(_) => println!("Object layers not yet supported"),
			};
		}

		main_window.set_layers(ModelRc::from(Rc::new(VecModel::from(layers))));
		main_window.set_selected_tileset_index(0);
	}
}