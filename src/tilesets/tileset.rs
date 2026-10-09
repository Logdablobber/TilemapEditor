use serde::{Deserialize, Serialize};
use tiny_skia::Pixmap;

use crate::{Message, updating::dialog::{DialogEvent, TilesetDialogEvent}, utils::{id, image_loader::ImageLoader}, widgets::property_editor::property::{HasProperties, Property, PropertyGroup, PropertyType}};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct TilesetData {
	pub text: String,
	pub id: u32,
	pub source_file: String,
	pub tile_height: u32,
	pub tile_width: u32,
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
	pub text: String,
	pub id: u32,
	pub cols: u32,
	pub rows: u32,
	pub source: Option<Pixmap>,
	pub source_file: String,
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

		let image = image.unwrap();

		let cols = image.width() / data.tile_width;
		let rows = image.height() / data.tile_height;

		Some(Self {
			text: data.text,
			id: data.id,
			cols: cols,
			rows: rows,
			source: Some(image),
			source_file: data.source_file,
			tile_height: data.tile_height,
			tile_width: data.tile_width,
			first_guid: 1 // this will get set in TileSetCollection
		})
	}

	pub fn with_source(data: TilesetData, source: Pixmap) -> Self {
		let cols = source.width() / data.tile_width;
		let rows = source.height() / data.tile_height;

		Self {
			text: data.text,
			id: data.id,
			cols: cols,
			rows: rows,
			source: Some(source),
			source_file: data.source_file,
			tile_height: data.tile_height,
			tile_width: data.tile_width,
			first_guid: 1 // this will get set in TileSetCollection
		}
	}

	pub fn from_image(source: Pixmap, tile_width: u32, tile_height: u32) -> Self {

		let cols = source.width() / tile_width;
		let rows = source.height() / tile_height;

		Self {
			text: "N/A".into(),
			id: id::bump_id(), 
			cols: cols,
			rows: rows,
			source: Some(source),
			source_file: "N/A".into(),
			tile_height: tile_height,
			tile_width: tile_width,
			first_guid: 1 // this will get set in TileSetCollection
		}
	}

	pub fn get_tile(&self, index: u32) -> Result<Pixmap, &'static str> {
	
		let x = (index % self.cols) * self.tile_width;
		let y = (index / self.cols) * self.tile_height;

		let rect = tiny_skia::IntRect::from_xywh(x as i32, y as i32, self.tile_width, self.tile_height).unwrap();

		self.source.as_ref().unwrap().clone_rect(rect).ok_or("Failed to clip rect")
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
			text: value.text.clone(),
			id: value.id,
			source_file: value.source_file.clone(),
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