use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::ops::{BitAndAssign, BitOr, Not};
use std::rc::Rc;
use std::sync::Arc;

use bitvec::prelude::*;
use include_assets::NamedArchive;
use slint::{ComponentHandle, Image, LogicalPosition, ModelExt, ToSharedString, VecModel};
use slint::{Model, ModelRc};

use crate::commands::command_processor::CommandProcessor;
use crate::primatives::point::Point;
use crate::serialization::serializable_layer::SerializableLayer::{SerializableObjectLayer, SerializableTileLayer};
use crate::serialization::serializable_world::SerializableWorld;
use crate::serialization::tilemap_serializer::TilemapSerializer;
use crate::tilesets::tile_collection::TileCollection;
use crate::utils::image_loader::ImageLoader;
use crate::utils::renderer::Renderer;
use crate::{Functions, LineData, MainWindow, SelectionPoint, SetTileCommand, SetTilesCommand, TileDiff, TileLayer, TileSet, TileSetCollection};
use crate::SelectItem;

pub struct Funcs {}

impl Funcs {
	pub fn init(window: Rc<MainWindow>, archive: Rc<NamedArchive>) {

		let mut functions = window.global::<Functions>();	
		let mut command_processor = Arc::new(CommandProcessor::new(window.clone()));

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

		let mut processor = command_processor.clone();
		// this modifies the layer in place
		// and so doesn't need to return anything
		functions.on_apply_selection(move |layer, selection, left, top| {

			let mut diffs: Vec<TileDiff> = Vec::with_capacity(selection.row_count());

			for item in selection.clone().iter() {
				let col = item.x + left;
				let row = item.y + top;

				if col >= layer.width {
					continue;
				}

				if row >= layer.height {
					return;
				}

				let index = row * layer.width + col;

				let from_tile = layer.data.row_data(index as usize).unwrap_or(0);

				diffs.push(TileDiff {
					x: col,
					y: row,
					layer_id: layer.id,
					from_id: from_tile,
					to_id: item.set_id,
				});
			}

			if diffs.len() == 1 {
				Arc::make_mut(&mut processor).run(Box::new(SetTileCommand {diff: diffs[0].clone()}));
				return;
			}

			Arc::make_mut(&mut processor).run(Box::new(SetTilesCommand {diffs: ModelRc::from(Rc::new(VecModel::from(diffs)))}));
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
			return rand::random_range(min..max);
		});

		let main_window_weak2 = window.as_weak();

		functions.on_serialize(move || {
			let main_window = main_window_weak2.unwrap();

			let json = TilemapSerializer::serialize(main_window).expect("Failed to serialize");

			let mut file = File::create("C:\\ProgramData\\GithubRepos\\TilemapEditor\\src\\Assets\\tilemap.json").expect("Couldn't open file");

			let _ = file.write_all(&json.into_bytes());
			println!("Saved!");
		});

		let main_window_weak3 = window.as_weak();
		functions.on_deserialize(move || {
			let main_window = main_window_weak3.unwrap();

			let world = TilemapSerializer::deserialize("C:\\ProgramData\\GithubRepos\\TilemapEditor\\src\\Assets\\tilemap.json").unwrap();

			let empty_image = ImageLoader::load(archive.clone(), "empty-image.png").expect("Failed to load empty image");

			Self::load_world(archive.clone(), empty_image, main_window, world);
		});

		Self::init_commands(window.clone(), &mut functions, command_processor);
	}

	fn init_commands(window: Rc<MainWindow>, functions: &mut Functions, command_processor: Arc<CommandProcessor>) {

		let mut processor_clone = command_processor.clone();
		let main_window_weak = window.as_weak();
		functions.on_undo(move || {
			Arc::make_mut(&mut processor_clone).undo(&main_window_weak);
		});

		let mut processor_clone1 = command_processor.clone();
		let main_window_weak1 = window.as_weak();
		functions.on_redo(move || {
			Arc::make_mut(&mut processor_clone1).redo(&main_window_weak1);
		});

		let mut processor_clone2 = command_processor.clone();
		functions.on_set_tile(move |command| {
			Arc::make_mut(&mut processor_clone2).run(Box::new(command));
		});

		let mut processor_clone3 = command_processor.clone();
		functions.on_set_tiles(move |command| {
			Arc::make_mut(&mut processor_clone3).run(Box::new(command));
		});
	}

	fn generate_2d_bool_array(width: usize, height: usize, value: bool) -> ModelRc<ModelRc<bool>> {
		let mut res: Vec<ModelRc<bool>> = Vec::with_capacity(height);

		for _ in 0..height {
			res.push(ModelRc::from(Rc::new(VecModel::from(vec![value; width]))));
		}

		return ModelRc::from(Rc::new(VecModel::from(res)));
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

			let local_tile_id = (tile_id - first_guid) as u32;
			let tile_pos = Point::new(i as i32 % cols, i as i32 / cols);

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

		return Renderer::batch_images(tile_data.values().collect(), 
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

	fn load_world(archive: Rc<NamedArchive>, empty_image: Image, main_window: MainWindow, world: SerializableWorld) {
		let mut tilesets: Vec<TileSet> = Vec::with_capacity(world.tilesets.len());

		for tileset in world.tilesets {
			tilesets.push(tileset.to_nonserializable(archive.clone()));
		}

		let tileset_collection = TileSetCollection::new(empty_image, tilesets);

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