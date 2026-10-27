use std::{fs::File, io::{Read, Write as _}, path::Path};

use iced::Task;
use rfd::FileDialog;

use crate::{Message, tilemap::tilemap_world::TilemapWorld};

pub fn load() -> Option<(TilemapWorld, Task<Message>)> {

	let file = FileDialog::new()
											.add_filter("Tilemap", &["etm"])
											.pick_file();

	if let Some(load_file) = file {
		let mut world = deserialize(load_file.as_path()).unwrap();

		let tasks = world.init();

		return Some((world, tasks));
	}

	return None;
}

pub fn save(world: &TilemapWorld) -> Result<(), Box<dyn std::error::Error>> {
	let file = FileDialog::new()
								.add_filter("Tilemap", &["etm"])
								.save_file();

	if let Some(save_file) = file {
		serialize(world, &save_file)?;
	}

	Ok(())
}

pub fn serialize(world: &TilemapWorld, path: &Path) -> Result<(), Box<dyn std::error::Error>> {

	// TODO: make tileset source image paths local
	let serialized = serde_json::to_string_pretty(world)?;

	let mut file = File::create(path)?;
	file.write_all(&serialized.into_bytes())?;
	Ok(())
}

pub fn deserialize(path: &Path) -> Result<TilemapWorld, Box<dyn std::error::Error>> {

	let mut file = File::open(path)?;

	let mut buf = Default::default();

	file.read_to_string(&mut buf)?;
	let world = serde_json::from_str(&buf)?;

	Ok(world)
}