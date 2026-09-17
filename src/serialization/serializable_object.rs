use serde::{ Serialize, Deserialize };

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SerializableObject {
	pub name: String,
	pub x: i32,
	pub y: i32,
	pub width: i32,
	pub height: i32,
	
}