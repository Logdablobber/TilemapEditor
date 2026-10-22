use std::{cell::RefCell, rc::Rc};

use iced::{Point, Rectangle, Size};

use crate::{Message, tile_selection::TileSelectionPoint, tilemap::{layer_definition::{LayerDefinitionCollection, LayerType}, tilemap_layer::{Layer as _, TileLayer, TilemapLayer}}, updating::tilemap::TilemapEvent, utils::extensions::vec::find_pop, widgets::{property_editor::property::{HasProperties, Property, PropertyGroup, PropertyType}, tilemap_canvas::ResizeDrag}};

#[derive(Debug, Default, Clone)]
pub struct Tilemap {
	pub name: String,
	pub id: u32,
	pub layers: Vec<TilemapLayer>,
	pub x: i32,
	pub y: i32,
	pub cols: usize,
	pub rows: usize,
	pub tile_width: usize,
	pub tile_height: usize,
	pub properties: Vec<Property>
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

	fn on_modified(id: u32, value: Property) -> Message {
		Message::Tilemap(TilemapEvent::UpdateProperty(id, value))
	}

	pub fn get_tiles(&mut self, 
					layer_id: u32,
					x: usize,
					y: usize,
					width: usize,
					height: usize,
					replace: Option<u32>) -> Option<Vec<TileSelectionPoint>> {

		let cols = self.cols;
		let rows = self.rows;

		let layer_maybe = self.get_layer_mut(layer_id);

		if let Some(layer) = layer_maybe &&
			let TilemapLayer::TileLayer(tile_layer) = layer {
			return Some(tile_layer.get_tiles(x, y, width, height, cols, rows, replace));
		}

		None
	}
}

impl HasProperties for Tilemap {
	fn get_properties(&self) -> Vec<PropertyGroup> {
		vec![
			PropertyGroup {
				name: "".to_string(),
				properties: vec![
					Property::new(
						self.id, 
						"Name", 
						PropertyType::String(self.name.clone()), 
						Some(Box::new(Self::on_modified))
					),
					Property::new(
						self.id,
						"Id",
						PropertyType::Uint(self.id.to_string()),
						None
					),
					Property::new(
						self.id,
						"X",
						PropertyType::Int(self.x.to_string()),
						Some(Box::new(Self::on_modified))
					),
					Property::new(
						self.id,
						"Y",
						PropertyType::Int(self.y.to_string()),
						Some(Box::new(Self::on_modified))
					),
					Property::new(
						self.id,
						"Columns",
						PropertyType::Uint(self.cols.to_string()),
						Some(Box::new(Self::on_modified))
					),
					Property::new(
						self.id,
						"Rows",
						PropertyType::Uint(self.rows.to_string()),
						Some(Box::new(Self::on_modified))
					),
					Property::new(
						self.id,
						"Tile Width",
						PropertyType::Uint(self.tile_width.to_string()),
						Some(Box::new(Self::on_modified))
					),
					Property::new(
						self.id,
						"Tile Height",
						PropertyType::Uint(self.tile_height.to_string()),
						Some(Box::new(Self::on_modified))
					),
				]
			},
			PropertyGroup {
				name: "Properties".to_string(),
				properties: self.properties.clone()
			}
		]
	}

	fn update_property(&mut self, value: &Property) {
		match value.name.as_str() {
			"Name" if let PropertyType::String(name) = &value.value => {
				self.name = name.clone();
			},
			"Id" if let PropertyType::Uint(id) = &value.value => {
				self.id = id.parse().unwrap_or(self.id);
			},
			"X" if let PropertyType::Int(x) = &value.value => {
				self.x = x.parse().unwrap_or_default();
			},
			"Y" if let PropertyType::Int(y) = &value.value => {
				self.y = y.parse().unwrap_or_default();
			},
			"Columns" if let PropertyType::Uint(cols) = &value.value => {
				self.cols = cols.parse().unwrap_or_default();
			},
			"Rows" if let PropertyType::Uint(rows) = &value.value => {
				self.rows = rows.parse().unwrap_or_default();
			},
			"Tile Width" if let PropertyType::Uint(tile_width) = &value.value => {
				self.tile_width = tile_width.parse().unwrap_or_default();
			},
			"Tile Height" if let PropertyType::Uint(tile_height) = &value.value => {
				self.tile_height = tile_height.parse().unwrap_or_default();
			},
			_ => {
				let property_maybe = self.properties.iter_mut().find(|property| property.name == value.name);

				if let Some(property) = property_maybe {
					property.value = value.value.clone();
				}
			}
		}
	}
}