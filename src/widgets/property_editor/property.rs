use std::fmt::Debug;

use crate::Message;

#[derive(Debug, Clone)]
pub enum PropertyType {
	None,
	Bool(bool),
	Int(String),
	Float(String),
	Uint(String),
	String(String),
}

unsafe impl Send for PropertyType {}

pub struct Property {
	pub name: String,
	pub value: PropertyType,
	pub on_modified: Option<Box<dyn Fn(PropertyType) -> Message>>
}

unsafe impl Send for Property {}
unsafe impl Sync for Property {}

impl Property {
	pub fn new(parent_id: u32, name: &str, value: PropertyType, on_modified: Option<Box<dyn Fn(u32, Property) -> Message + 'static>>) -> Self {

		let function = Self::get_on_modified(parent_id, name.to_string(), on_modified);

		Self { name: name.to_string(), value: value, on_modified: function }
	}

	fn get_on_modified(parent_id: u32, name: String, on_modified: Option<Box<dyn Fn(u32, Property) -> Message + 'static>>) -> Option<Box<dyn Fn(PropertyType) -> Message + 'static>> {
		if let Some(modified) = on_modified {
			return Some(Box::new(move |new_value: PropertyType| {
				modified(parent_id, Property { name: name.clone(), value: new_value, on_modified: None })
			}))
		}

		None
	}
}

impl Debug for Property {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("Property")
			.field("name", &self.name)
			.field("value", &self.value)
			.finish()
	}
}

impl Clone for Property {
	fn clone(&self) -> Self {
		Self { 
			name: self.name.clone(), 
			value: self.value.clone(), 
			on_modified: None
		}
	}
}

pub struct PropertyGroup {
	pub name: String,
	pub properties: Vec<Property>
}

pub trait HasProperties {
	fn get_properties(&self) -> Vec<PropertyGroup>;

	fn update_property(&mut self, value: &Property);
}