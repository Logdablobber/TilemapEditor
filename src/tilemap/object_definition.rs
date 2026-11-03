
use iced::wgpu::naga::FastHashMap;
use serde::{Deserialize, Serialize};

use crate::{utils::id::ID, widgets::property_editor::property::PropertyData};

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct ObjectDefinition {
	pub name: String,
	pub id: ID,
	pub width: usize,
	pub height: usize,
	pub properties: Vec<PropertyData>
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(into = "Vec<ObjectDefinition>")]
#[serde(from = "Vec<ObjectDefinition>")]
pub struct ObjectDefinitionCollection {
	objs: FastHashMap<ID, ObjectDefinition>
}

impl ObjectDefinitionCollection {
	#[inline]
	pub fn add_obj(&mut self, obj: ObjectDefinition) {
		self.objs.insert(obj.id, obj);
	}

	pub fn get_obj(&self, id: ID) -> Option<&ObjectDefinition> {
		self.objs.get(&id)
	}
}

impl Into<Vec<ObjectDefinition>> for ObjectDefinitionCollection {
	fn into(self) -> Vec<ObjectDefinition> {
		self.objs.values().into_iter().cloned().collect()
	}
}

impl From<Vec<ObjectDefinition>> for ObjectDefinitionCollection {
	fn from(value: Vec<ObjectDefinition>) -> Self {
		let mut new_objs = ObjectDefinitionCollection::default();

		for item in value {
			new_objs.add_obj(item);
		}

		new_objs
	}
}