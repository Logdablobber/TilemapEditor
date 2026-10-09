use crate::tilemap::{tilemap::Tilemap, tilemap_world::TilemapWorld};

pub struct MapState {
	tilemaps: Vec<Tilemap>
}

impl MapState {
	pub fn save(world: &TilemapWorld) -> Self {
		Self {
			tilemaps: world.tilemaps.clone() 
		}
	}

	pub fn load(&self, world: &mut TilemapWorld) {
		world.tilemaps = self.tilemaps.clone();
	}
}