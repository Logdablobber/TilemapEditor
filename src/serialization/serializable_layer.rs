use std::rc::Rc;

use serde::{ Serialize, Deserialize };
use slint::{ModelRc, ToSharedString, VecModel};

use crate::{TileLayer, serialization::serializable_object::SerializableObject};

#[derive(Serialize, Deserialize)]
pub enum SerializableLayer {
	SerializableTileLayer(SerializableTileLayer),
	SerializableObjectLayer(SerializableObjectLayer),
}

#[derive(Serialize, Deserialize)]
pub struct SerializableTileLayer {
	pub name: String,
	pub id: i32,
	pub width: i32,
	pub height: i32,
	pub data: Vec<i32>,
}

impl SerializableTileLayer {
	pub fn to_nonserializable(&self) -> TileLayer {
		TileLayer {
			name: self.name.to_shared_string(),
			id: self.id,
			height: self.height,
			width: self.width,
			data: ModelRc::from(Rc::new(VecModel::from(self.data.to_owned())))
		}
	}
}

#[derive(Serialize, Deserialize)]
pub struct SerializableObjectLayer {
	pub name: String,
	pub id: i32,
	pub data: Vec<SerializableObject>
}