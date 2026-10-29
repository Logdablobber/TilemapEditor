use std::{ fs::File, io::{ Read, Write as _ }, path::Path };

use crate::{ log, tilemap::tilemap_world::TilemapWorld };

pub fn serialize(world: &TilemapWorld, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: make tileset source image paths local
    let serialized = serde_json::to_string_pretty(world)?;

    let mut file = File::create(path)?;
    file.write_all(&serialized.into_bytes())?;

    log!("Saved map to {:?}", path);
    Ok(())
}

pub fn deserialize(path: &Path) -> Result<TilemapWorld, Box<dyn std::error::Error>> {
    let mut file = File::open(path)?;

    let mut buf = Default::default();

    file.read_to_string(&mut buf)?;
    let world = serde_json::from_str(&buf)?;

    log!("Loaded map from {:?}", path);

    Ok(world)
}
