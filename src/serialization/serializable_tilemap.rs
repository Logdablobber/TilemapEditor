use serde::{ Serialize, Deserialize };

use crate::serialization::serializable_layer::SerializableLayer;

#[derive(Serialize, Deserialize)]
pub struct SerializableTilemap {
	pub name: String,
	pub layers: Vec<SerializableLayer>,
	pub x: i32,
	pub y: i32,
}