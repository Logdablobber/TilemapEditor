use tiny_skia::Pixmap;

use crate::{tilesets::tileset_collection::TilesetCollection, utils::funcs::Funcs};

#[derive(Debug, Default, Clone)]
pub struct TilemapWorld {
	pub tilemaps: Vec<Tilemap>,
	pub tilesets: TilesetCollection
}

impl TilemapWorld {
	pub fn build_maps(&mut self) {
		for tilemap in &mut self.tilemaps {
			tilemap.build_layers(&self.tilesets);
		}
	}
}

#[derive(Debug, Default, Clone)]
pub struct Tilemap {
	pub name: String,
	pub layers: Vec<TilemapLayer>,
	pub x: i32,
	pub y: i32,
	pub width: usize,
	pub height: usize,
}

impl Tilemap {
	pub fn build_layers(&mut self, tilesets: &TilesetCollection) {
		for layer in &mut self.layers {
			if let TilemapLayer::TileLayer(tile_layer) = layer {
				if tile_layer.image.is_some() {
					continue;
				}

				tile_layer.image = Some(Funcs::build_layer(tilesets, &tile_layer.data, self.width, self.height, tilesets.get_width(), tilesets.get_height(), tiny_skia::Color::TRANSPARENT));
			}
		}
	}
}

#[derive(Debug, Default, Clone)]
pub enum TilemapLayer {
	#[default]
	None,
	TileLayer(TilemapTileLayer)
}

#[derive(Debug, Clone)]
pub struct TilemapTileLayer {
	pub name: String,
	pub id: i32,
	pub data: Vec<u32>,
	pub image: Option<Pixmap>
}