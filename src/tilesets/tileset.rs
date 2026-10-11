use iced::Color;
use serde::{Deserialize, Serialize};
use tiny_skia::Pixmap;

use crate::{Message, updating::dialog::{DialogEvent, TilesetDialogEvent}, utils::{id, image_loader::ImageLoader}, widgets::property_editor::property::{HasProperties, Property, PropertyGroup, PropertyType}};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct TilesetData {
	pub text: String,
	pub id: u32,
	pub source_file: String,
	pub tile_height: u32,
	pub tile_width: u32
}

impl TilesetData {
	fn new(name: String, source_file: String, tile_height: u32, tile_width: u32) -> Self {
		Self {
			text: name,
			id: id::bump_id(),
			source_file: source_file,
			tile_height: tile_height,
			tile_width: tile_width
		}
	}

	fn on_modified(id: u32, value: Property) -> Message {
		Message::Dialog(DialogEvent::TilesetDialog(TilesetDialogEvent::UpdateProperty(id, value)))
	}
}

impl HasProperties for TilesetData {
	fn get_properties(&self) -> Vec<PropertyGroup> {
		vec![
			PropertyGroup {
				name: "Tileset".to_string(),
				properties: vec![
					Property::new(
						self.id.clone(), 
						"Name",
						PropertyType::String(self.text.clone()),
						Some(Box::new(Self::on_modified))),
					Property::new(
						self.id.clone(),
						"Id",
						PropertyType::Uint(self.id.to_string()),
						None),
					Property::new(
						self.id.clone(),
						"File",
						PropertyType::String(self.source_file.clone()),
						None)
				]
			},
			PropertyGroup {
				name: String::new(),
				properties: vec![
					Property::new(
						self.id.clone(),
						"Tile Width",
						PropertyType::Uint(self.tile_width.to_string()),
						Some(Box::new(Self::on_modified))
					),
					Property::new(
						self.id.clone(),
						"Tile Height",
						PropertyType::Uint(self.tile_height.to_string()),
						Some(Box::new(Self::on_modified))
					)
				]
			}
		]
	}

	fn update_property(&mut self, value: Property) {
		match value.name.as_str() {
			"Name" => {
				if let PropertyType::String(name) = value.value {
					self.text = name;
				}
			},
			"File" => {
				if let PropertyType::String(file) = value.value {
					self.source_file = file;
				}
			},
			"Tile Width" => {
				if let PropertyType::Uint(width) = value.value {
					self.tile_width = width.parse().unwrap();
				}
			},
			"Tile Height" => {
				if let PropertyType::Uint(height) = value.value {
					self.tile_height = height.parse().unwrap();
				}
			},
			_ => {
				println!("Unknown tileset property '{}'", value.name)
			}
		}
	}
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Tileset {
	pub text: Box<str>,
	pub id: u32,
	pub cols: u32,
	pub rows: u32,
	pub source: Option<Pixmap>,
	pub source_file: Box<str>,
	tile_average_colors: Vec<Option<Color>>,
	pub tile_height: u32,
	pub tile_width: u32,
	pub first_guid: usize
}

impl Tileset {
	pub fn new(data: TilesetData) -> Option<Self> {
		let image = ImageLoader::load(data.source_file.as_str(), false);

		if image.is_none() {
			return None;
		}

		return Some(Self::with_source(data, image.unwrap()));
	}

	pub fn with_source(data: TilesetData, source: Pixmap) -> Self {
		let cols = source.width() / data.tile_width;
		let rows = source.height() / data.tile_height;

		let mut tile_average_colors = Vec::with_capacity((cols * rows) as usize);

		for y in 0..rows {
			for x in 0..cols {
				let mut total_red = 0.0;
				let mut total_green = 0.0;
				let mut total_blue = 0.0;
				let mut pixel_count = 0.0_f32;

				for y1 in 0..data.tile_height {
					for x1 in 0..data.tile_width {
						let x_pos = x * data.tile_width + x1;
						let y_pos = y * data.tile_height + y1;

						let possible_color = source.pixel(x_pos, y_pos);

						if possible_color.is_none_or(|color| color.alpha() == 0) {
							continue;
						}

						let color = possible_color.unwrap();

						// divide alpha by 255^2 so that I don't have to divide
						// each of the other components too
						let alpha = color.alpha() as f32 / (255.0 * 255.0);
						total_red += color.red() as f32 * alpha;
						total_green += color.green() as f32 * alpha;
						total_blue += color.blue() as f32 * alpha;
						pixel_count += 1.0;
					}
				}

				if pixel_count == 0.0 {
					tile_average_colors.push(None);
					continue;
				}

				let color = Color::from_rgba(total_red / pixel_count, total_green / pixel_count, total_blue / pixel_count, 1.0);

				tile_average_colors.push(Some(color));
			}
		}

		Self {
			text: data.text.into_boxed_str(),
			id: data.id,
			cols: cols,
			rows: rows,
			source: Some(source),
			source_file: data.source_file.into_boxed_str(),
			tile_average_colors: tile_average_colors,
			tile_height: data.tile_height,
			tile_width: data.tile_width,
			first_guid: 1 // this will get set in TileSetCollection
		}
	}

	pub fn get_tile(&self, index: u32) -> Result<Pixmap, &'static str> {
	
		let x = (index % self.cols) * self.tile_width;
		let y = (index / self.cols) * self.tile_height;

		let rect = tiny_skia::IntRect::from_xywh(x as i32, y as i32, self.tile_width, self.tile_height).unwrap();

		self.source.as_ref().unwrap().clone_rect(rect).ok_or("Failed to clip rect")
	}

	pub fn get_tile_average(&self, index: usize) -> Option<Color> {

		self.tile_average_colors[index]
	}

	pub fn count(&self) -> usize {
		(self.cols * self.rows) as usize
	}
}

impl std::fmt::Display for Tileset {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str(&self.text)
	}
}

impl std::fmt::Display for TilesetData {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str(&self.text)
	}
}

impl From<&Tileset> for TilesetData {
	fn from(value: &Tileset) -> Self {
		Self {
			text: value.text.clone().into_string(),
			id: value.id,
			source_file: value.source_file.clone().into_string(),
			tile_height: value.tile_height,
			tile_width: value.tile_width
		}
	}
}

impl From<&TilesetData> for Tileset {
	fn from(value: &TilesetData) -> Self {
		Self::new(value.clone()).expect(format!("Failed to load tileset with source file {}", value.source_file).as_str())
	}
}