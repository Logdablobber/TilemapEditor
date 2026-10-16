use std::{cell::RefCell, rc::Rc};

use enum_dispatch::enum_dispatch;
use iced::Size;

use crate::{tilemap::layer_definition::LayerDefinitionCollection, widgets::tilemap_canvas::ResizeDrag};

#[enum_dispatch]
pub trait Layer {
	fn get_name(&self) -> String;

	fn get_id(&self) -> u32;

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

impl Layer for TileLayer {
	fn get_name(&self) -> String {
		return self.layer_defs.borrow().get_layer_name(self.id).unwrap().clone();
	}

	fn get_id(&self) -> u32 {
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

#[enum_dispatch(Layer)]
#[derive(Debug, Clone)]
pub enum TilemapLayer {
	None(NoneLayer),
	TileLayer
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

#[derive(Default, Debug, Clone)]
pub struct NoneLayer {}

impl Layer for NoneLayer {
	fn get_name(&self) -> String {
		panic!("Layer doesn't exist")
	}

	fn get_id(&self) -> u32 {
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

#[derive(Debug, Clone)]
pub struct TileLayer {
	pub layer_defs: Rc<RefCell<LayerDefinitionCollection>>,
	pub id: u32,
	pub enabled: bool,
	#[allow(dead_code)]
	pub visible: bool,

	pub data: Vec<u32>,
}

impl TileLayer {
	pub fn set_tile(&mut self, index: usize, tile_id: u32) {
	
		self.data[index] = tile_id;
	}

	pub fn update_size(&mut self, anchor: ResizeDrag, old_size: Size<usize>, new_size: Size<usize>) {
		match anchor {
			ResizeDrag::None | ResizeDrag::Center => {},

			ResizeDrag::Top => {
				assert!(old_size.width == new_size.width, "Width must be the same when vertically resizing");

				self.resize_top(new_size, old_size);
			},

			ResizeDrag::TopLeft => {
				self.resize_left(new_size, old_size);

				self.resize_top(new_size, old_size);
			},

			ResizeDrag::TopRight => {
				self.resize_right(new_size, old_size);

				self.resize_top(new_size, old_size);
			}

			ResizeDrag::Bottom => {
				assert!(old_size.width == new_size.width, "Width must be the same when vertically resizing");

				self.resize_bottom(new_size, old_size);
			},

			ResizeDrag::BottomLeft => {
				self.resize_left(new_size, old_size);

				self.resize_bottom(new_size, old_size);
			},

			ResizeDrag::BottomRight => {
				self.resize_right(new_size, old_size);

				self.resize_bottom(new_size, old_size);
			}

			ResizeDrag::Left => {
				assert!(old_size.height == new_size.height, "Height must be the same when horizontally resizing");

				self.resize_left(new_size, old_size);
			},

			ResizeDrag::Right => {
				assert!(old_size.height == new_size.height, "Height must be the same when horizontally resizing");

				self.resize_right(new_size, old_size);
			}
		}
	}

	fn resize_top(&mut self, new_size: Size<usize>, old_size: Size<usize>) {
		let height_dif = new_size.height as i32 - old_size.height as i32;

		if height_dif == 0 {
			return;
		}

		if height_dif < 0 {
			self.data.drain((new_size.height * new_size.width)..(old_size.height * new_size.width));
			return;
		}

		self.data.append(&mut vec![0; height_dif as usize * new_size.width]);
	}

	fn resize_bottom(&mut self, new_size: Size<usize>, old_size: Size<usize>) {
		let height_dif = new_size.height as i32 - old_size.height as i32;

		if height_dif == 0 {
			return;
		}

		if height_dif < 0 {
			self.data.drain(0..(height_dif.abs() as usize * new_size.width));
			return;
		}

		self.data.splice(..0, vec![0; height_dif as usize * new_size.width]);
	}

	fn resize_left(&mut self, new_size: Size<usize>, old_size: Size<usize>) {
		let width_dif = new_size.width as i32 - old_size.width as i32;

		if width_dif == 0 {
			return;
		}

		if width_dif < 0 {
			for y in (0..new_size.height).rev() {
				let y1 = y * old_size.width;

				self.data.drain((y1 + new_size.width)..(y1 + old_size.width));
			}
			return;
		}

		for y in (0..new_size.height).rev() {
			let y1 = y * old_size.width;
			let index = y1 + old_size.width;

			self.data.splice(index..index, vec![0; width_dif as usize]);
		}
	}

	fn resize_right(&mut self, new_size: Size<usize>, old_size: Size<usize>) {
		let width_dif = new_size.width as i32 - old_size.width as i32;

		if width_dif == 0 {
			return;
		}

		if width_dif < 0 {
			for y in (0..new_size.height).rev() {
				let y1 = (y + 1) * old_size.width;

				self.data.drain((y1 - (width_dif.abs() as usize))..y1);
			}
			return;
		}

		for y in (0..new_size.height).rev() {
			let y1 = (y + 1) * old_size.width;

			self.data.splice(y1..y1, vec![0; width_dif as usize]);
		}
	}
}