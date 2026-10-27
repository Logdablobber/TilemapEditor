use std::{cell::RefCell, rc::Rc};

use enum_dispatch::enum_dispatch;
use iced::Size;
use serde::{Deserialize, Serialize};

use crate::{tile_selection::TileSelectionPoint, tilemap::layer_definition::{LayerDefinitionCollection, LayerType}, utils::id::ID, widgets::tilemap_canvas::ResizeDrag};

#[enum_dispatch]
pub trait Layer {
	fn get_name(&self) -> String;

	fn get_id(&self) -> ID;

	fn is_tile_layer(&self) -> bool;

	#[allow(unused)]
	fn is_object_layer(&self) -> bool;

	fn get_enabled(&self) -> bool;
	fn set_enabled(&mut self, enabled: bool);

	#[allow(unused)]
	fn get_visible(&self) -> bool;
	#[allow(unused)]
	fn set_visible(&mut self, visible: bool);
}

#[enum_dispatch(Layer)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum TilemapLayer {
	None(NoneLayer),
	TileLayer(TileLayer)
}

impl Default for TilemapLayer {
	fn default() -> Self {
		NoneLayer::default().into()
	}
}

impl TilemapLayer {

	pub fn update_tile_ids(&mut self, old_first_guids: &Vec<u32>, new_first_guids: &Vec<u32>) {
		if let TilemapLayer::TileLayer(tile_layer) = &mut *self {

			let tileset_len = old_first_guids.len();
		
			for i in 0..tile_layer.data.len() {

				let guid = tile_layer.data[i];

				for j in 0..tileset_len {
					let first_guid = old_first_guids[j];

					if guid < first_guid {
						continue;
					}

					if j == tileset_len - 1 || 
						guid < old_first_guids[j + 1] {
						
						tile_layer.data[i] = guid - old_first_guids[j] + new_first_guids[j];
						break;
					}
				} 
			}
		}
	}
}

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct NoneLayer {}

impl Layer for NoneLayer {
	fn get_name(&self) -> String {
		panic!("Layer doesn't exist")
	}

	fn get_id(&self) -> ID {
		panic!("Layer doesn't exist")
	}

	fn is_tile_layer(&self) -> bool {
		panic!("Layer doesn't exist")
	}

	fn is_object_layer(&self) -> bool {
		panic!("Layer doesn't exist")
	}

	fn get_enabled(&self) -> bool {
		panic!("Layer doesn't exist")
	}

	fn set_enabled(&mut self, _enabled: bool) {
		panic!("Layer doesn't exist")
	}

	fn get_visible(&self) -> bool {
		panic!("Layer doesn't exist")
	}

	fn set_visible(&mut self, _visible: bool) {
		panic!("Layer doesn't exist")
	}
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TileLayer {
	#[serde(skip)]
	pub layer_defs: Rc<RefCell<LayerDefinitionCollection>>,
	pub id: ID,
	pub enabled: bool,
	#[allow(dead_code)]
	pub visible: bool,

	pub cols: usize,
	pub rows: usize,

	pub data: Vec<u32>,
}

impl TileLayer {
	pub fn set_tile(&mut self, x: usize, y: usize, tile_id: u32) {
		if x >= self.cols || y >= self.rows {
			panic!("Index out of range!");
		}

		self.data[y * self.cols + x] = tile_id;
	}

	pub fn get_tile(&self, x: usize, y: usize) -> u32 {
		if x >= self.cols || y >= self.rows {
			panic!("Index out of range!");
		}

		self.data[y * self.cols + x]
	}

	pub fn update_size(&mut self, anchor: ResizeDrag, new_size: Size) {
		let new_size_tiles = Size::new((new_size.width / self.get_tile_width() as f32).ceil() as usize,
													(new_size.height / self.get_tile_height() as f32).ceil() as usize);

		match anchor {
			ResizeDrag::None | ResizeDrag::Center => {},

			ResizeDrag::Top => {
				assert!(self.cols == new_size_tiles.width, "Width must be the same when vertically resizing");

				self.resize_top(new_size_tiles);
			},

			ResizeDrag::TopLeft => {
				self.resize_left(new_size_tiles);

				self.resize_top(new_size_tiles);
			},

			ResizeDrag::TopRight => {
				self.resize_right(new_size_tiles);

				self.resize_top(new_size_tiles);
			}

			ResizeDrag::Bottom => {
				assert!(self.cols == new_size_tiles.width, "Width must be the same when vertically resizing");

				self.resize_bottom(new_size_tiles);
			},

			ResizeDrag::BottomLeft => {
				self.resize_left(new_size_tiles);

				self.resize_bottom(new_size_tiles);
			},

			ResizeDrag::BottomRight => {
				self.resize_right(new_size_tiles);

				self.resize_bottom(new_size_tiles);
			}

			ResizeDrag::Left => {
				assert!(self.rows == new_size_tiles.height, "Height must be the same when horizontally resizing");

				self.resize_left(new_size_tiles);
			},

			ResizeDrag::Right => {
				assert!(self.rows == new_size_tiles.height, "Height must be the same when horizontally resizing");

				self.resize_right(new_size_tiles);
			}
		}
	}

	fn resize_top(&mut self, new_size: Size<usize>) {
		let height_dif = new_size.height as i32 - self.rows as i32;

		if height_dif == 0 {
			return;
		}

		if height_dif < 0 {
			self.data.drain(0..(height_dif.abs() as usize * new_size.width));

			self.rows = new_size.height;
			return;
		}

		self.data.splice(..0, vec![0; height_dif as usize * new_size.width]);
		self.rows = new_size.height;
	}

	fn resize_bottom(&mut self, new_size: Size<usize>) {
		let height_dif = new_size.height as i32 - self.rows as i32;

		if height_dif == 0 {
			return;
		}

		if height_dif < 0 {
			self.data.drain((new_size.height * new_size.width)..(self.rows * new_size.width));

			self.rows = new_size.height;
			return;
		}

		self.data.append(&mut vec![0; height_dif as usize * new_size.width]);
		self.rows = new_size.height;
	}

	fn resize_left(&mut self, new_size: Size<usize>) {
		let width_dif = new_size.width as i32 - self.cols as i32;

		if width_dif == 0 {
			return;
		}

		if width_dif < 0 {
			for y in (0..self.rows).rev() {
				let y1 = y * self.cols;

				self.data.drain((y1)..(y1 + width_dif.abs() as usize));
			}

			self.cols = new_size.width;
			return;
		}

		for y in (0..self.rows).rev() {
			let y1 = y * self.cols;

			self.data.splice(y1..y1, vec![0; width_dif as usize]);
		}
		self.cols = new_size.width
	}

	fn resize_right(&mut self, new_size: Size<usize>) {

		let width_dif = new_size.width as i32 - self.cols as i32;

		if width_dif == 0 {
			return;
		}

		if width_dif < 0 {
			for y in (0..self.rows).rev() {
				let y1 = (y + 1) * self.cols;

				self.data.drain((y1 - (width_dif.abs() as usize))..y1);
			}
			self.cols = new_size.width;
			return;
		}

		for y in (0..self.rows).rev() {
			let y1 = (y + 1) * self.cols;

			self.data.splice(y1..y1, vec![0; width_dif as usize]);
		}
		self.cols = new_size.width;
	}

	pub fn get_tiles(&mut self, 
						x: usize, 
						y: usize, 
						width: usize, 
						height: usize, 
						replace: Option<u32>) -> Vec<TileSelectionPoint> {
		let mut selection = Vec::with_capacity(width * height);

		for y1 in y..(y + height) {
			for x1 in x..(x + width) {
				if x1 >= self.cols || y1 >= self.rows {
					selection.push(TileSelectionPoint::new(x1 - x, y1 - y, 0));
					continue;
				}

				selection.push(TileSelectionPoint::new(x1 - x, y1 - y, self.get_tile(x1, y1)));

				if let Some(replace_index) = replace {
					self.set_tile(x1, y1, replace_index);
				}
			}
		}

		selection
	}

	pub fn get_tile_width(&self) -> usize {
		let layers = self.layer_defs.borrow();
		let layer = layers.get_layer_by_id(self.id).unwrap();

		if let LayerType::TileLayer(tile_layer) = layer.layer_type {
			return tile_layer.tile_width;
		}

		panic!("Not a tile layer!");
	}

	pub fn get_tile_height(&self) -> usize {
		let layers = self.layer_defs.borrow();
		let layer = layers.get_layer_by_id(self.id).unwrap();

		if let LayerType::TileLayer(tile_layer) = layer.layer_type {
			return tile_layer.tile_height;
		}

		panic!("Not a tile layer!");
	}
}

impl Layer for TileLayer {
	fn get_name(&self) -> String {
		return self.layer_defs.borrow().get_layer_name(self.id).unwrap().clone();
	}

	fn get_id(&self) -> ID {
		self.id
	}

	fn is_tile_layer(&self) -> bool {
		true
	}

	fn is_object_layer(&self) -> bool {
		false
	}

	fn get_enabled(&self) -> bool {
		self.enabled
	}

	fn set_enabled(&mut self, enabled: bool) {
		self.enabled = enabled;
	}

	fn get_visible(&self) -> bool {
		self.visible
	}

	fn set_visible(&mut self, visible: bool) {
		self.visible = visible;
	}
}