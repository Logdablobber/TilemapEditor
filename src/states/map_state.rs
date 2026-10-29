use iced::Task;

use crate::{
    Message,
    tilemap::{ tilemap::Tilemap, tilemap_world::TilemapWorld },
    tilesets::tileset::TilesetData,
};

pub struct MapState {
    tilemaps: Vec<Tilemap>,
    tilesets: Vec<TilesetData>,
}

impl MapState {
    pub fn save(world: &TilemapWorld) -> Self {
        Self {
            tilemaps: world.tilemaps.clone(),
            tilesets: world.tilesets.get_tileset_data(),
        }
    }

    pub fn load(&self, world: &mut TilemapWorld) -> Task<Message> {
        world.tilemaps = self.tilemaps.clone();
        // TODO: Make this only occur when the tilesets change
        world.tilesets.set_tilesets(self.tilesets.clone())
    }
}
