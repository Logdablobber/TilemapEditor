use std::{cell::RefCell, rc::Rc};

use iced::{Point, Rectangle, Size};

use crate::{tilemap::{layer_definition::{LayerDefinitionCollection, LayerType}, tilemap_layer::{Layer as _, TileLayer, TilemapLayer}}, utils::extensions::vec::find_pop, widgets::tilemap_canvas::ResizeDrag};

#[derive(Debug, Default, Clone)]
pub struct Tilemap {
	#[allow(dead_code)]
	pub name: String,
	pub id: u32,
	pub layers: Vec<TilemapLayer>,
	pub x: i32,
	pub y: i32,
	pub cols: usize,
	pub rows: usize,
	pub tile_width: usize,
	pub tile_height: usize,
}

impl Tilemap {

	pub fn get_layer(&self, id: u32) -> Option<&TilemapLayer> {
		self.layers.iter().find(|x| {
		
			if let TilemapLayer::TileLayer(tile_layer) = x  {
				return tile_layer.id == id;
			}

			// TODO: Implement object layers
			return false;
		})
	}

	pub fn get_layer_mut(&mut self, id: u32) -> Option<&mut TilemapLayer> {
		self.layers.iter_mut().find(move |x| {
		
			if let TilemapLayer::TileLayer(tile_layer) = x  {
				return tile_layer.id == id;
			}

			// TODO: Implement object layers
			return false;
		})
	}

	pub fn update_layers(&mut self, layer_defs: Rc<RefCell<LayerDefinitionCollection>>) {

		let new_layer_defs = layer_defs.borrow();
		println!("{:?}", new_layer_defs);
		let layer_count = new_layer_defs.count();

		let mut new_layers = Vec::with_capacity(layer_count);
	
		for i in 0..layer_count {

			let layer_def = new_layer_defs.get_layer(i);

			if let Some(existing_layer) = self.layers.find_pop(|map| map.get_id() == layer_def.id) &&
				layer_def.layer_type.is_same(&existing_layer) {
				new_layers.push(existing_layer.clone());
			}
			else {
				new_layers.push(match layer_def.layer_type {
					LayerType::None => panic!("Added non-existent layer"),
					LayerType::TileLayer => TilemapLayer::TileLayer(TileLayer {
						layer_defs: layer_defs.clone(),
						id: layer_def.id,
						enabled: true,
						visible: true,
						data: vec![0; self.cols * self.rows]
					}),
					LayerType::ObjectLayer => todo!(),
				});
			}
		}

		self.layers = new_layers;
	}

	pub fn update_size(&mut self, 
						anchor: ResizeDrag, 
						new_pos: Point, 
						new_size: Size) {
		self.x = new_pos.x as i32;
		self.y = new_pos.y as i32;

		let old_size = Size::new(self.cols, self.rows);

		self.cols = (new_size.width / self.tile_width as f32).floor() as usize;
		self.rows = (new_size.height / self.tile_height as f32).floor() as usize;

		if matches!(anchor, ResizeDrag::None | ResizeDrag::Center) {
			return;
		}

		for layer in &mut self.layers {
			if let TilemapLayer::TileLayer(tile_layer) = layer {
				tile_layer.update_size(anchor, old_size, Size::new(self.cols, self.rows));
			}
		}
	}

	pub fn width(&self) -> usize {
		self.cols * self.tile_width
	}

	pub fn height(&self) -> usize {
		self.rows * self.tile_height
	}

	pub fn get_rect(&self) -> Rectangle {
		Rectangle::new(Point::new(self.x as f32, self.y as f32), Size::new(self.width() as f32, self.height() as f32))
	}
}