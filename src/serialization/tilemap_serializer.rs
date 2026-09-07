use std::{error::Error, fs::File, io::Read};

use slint::{Model, ToSharedString};

use crate::{MainWindow, TileSetCollection, serialization::{serializable_layer::{SerializableLayer, SerializableTileLayer}, serializable_object::SerializableObject, serializable_tilemap::SerializableTilemap, serializable_tileset::SerializableTileset, serializable_world::SerializableWorld}};

pub struct TilemapSerializer {}

impl TilemapSerializer {
	pub fn serialize(main_window: MainWindow) -> Result<String, serde_json::Error> {
		let layers = main_window.get_layers();

		let mut s_layers: Vec<SerializableLayer> = vec![];

		for i in 0..layers.row_count() {
			let tile_layer = layers.row_data(i).unwrap();

			let s_layer = SerializableTileLayer {
				name: tile_layer.name.to_string(),
				id: tile_layer.id,
				width: tile_layer.width,
				height: tile_layer.height,
				data: tile_layer.data.iter().collect()
			};

			s_layers.push(SerializableLayer::SerializableTileLayer(s_layer));
		}

		let tilesets = main_window.get_tilesets();

		let mut s_tilesets: Vec<SerializableTileset> = vec![];

		for tileset in tilesets.tilesets.iter() {
			let s_tileset = SerializableTileset {
				path: tileset.SourceFile.to_string(),
				first_guid: tileset.FirstGUID,
				tile_width: tileset.TileWidth,
				tile_height: tileset.TileHeight,
			};

			s_tilesets.push(s_tileset);
		}

		let s_tilemap = SerializableTilemap {
			name: "test".to_string(),
			layers: s_layers,
			x: 0,
			y: 0,
		};

		let s_world = SerializableWorld {
			tilesets: s_tilesets,
			tilemaps: vec![s_tilemap],
		};

		return serde_json::to_string_pretty(&s_world);
	}

	pub fn deserialize(path: &str) -> Result<SerializableWorld, std::io::Error> {
		let mut file = File::open(path)?;

		let mut buf: String = String::default();

		let _ = file.read_to_string(&mut buf)?;

		let world: SerializableWorld = serde_json::from_str(&buf.into_boxed_str()).unwrap();

		return Ok(world);
	}
}