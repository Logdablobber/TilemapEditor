use std::{ fmt::Debug, sync::Arc };

use iced::widget::image::Handle;
use serde::{ Deserialize, Serialize };

use crate::{ Message, utils::id::ID };

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PropertyType {
    None,
    Bool(bool),
    Int(String),
    Float(String),
    Uint(String),
    String(String),
    Point(String, String),
    Size(String, String),
    #[serde(skip)] Image(Arc<Handle>),
}

unsafe impl Send for PropertyType {}

#[derive(Serialize, Deserialize)]
pub struct Property {
    pub name: String,
    pub value: PropertyType,
    #[serde(skip)]
    pub on_modified: Option<Box<dyn Fn(PropertyType) -> Message>>,
}

impl PartialEq for Property {
	fn eq(&self, other: &Self) -> bool {
		self.name == other.name && self.value == other.value
	}

	fn ne(&self, other: &Self) -> bool {
		!self.eq(other)
	}
}

unsafe impl Send for Property {}
unsafe impl Sync for Property {}

impl Property {
    pub fn new(
        parent_id: ID,
        name: &str,
        value: PropertyType,
        on_modified: Option<Box<dyn (Fn(ID, Property) -> Message) + 'static>>
    ) -> Self {
        let function = Self::get_on_modified(parent_id, name.to_string(), on_modified);

        Self { name: name.to_string(), value: value, on_modified: function }
    }

    fn get_on_modified(
        parent_id: ID,
        name: String,
        on_modified: Option<Box<dyn (Fn(ID, Property) -> Message) + 'static>>
    ) -> Option<Box<dyn (Fn(PropertyType) -> Message) + 'static>> {
        if let Some(modified) = on_modified {
            return Some(
                Box::new(move |new_value: PropertyType| {
                    modified(parent_id, Property {
                        name: name.clone(),
                        value: new_value,
                        on_modified: None,
                    })
                })
            );
        }

        None
    }
}

impl Debug for Property {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Property").field("name", &self.name).field("value", &self.value).finish()
    }
}

impl Clone for Property {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            value: self.value.clone(),
            on_modified: None,
        }
    }
}

pub struct PropertyGroup {
    pub name: String,
    pub properties: Vec<Property>,
}

pub trait HasProperties {
    fn get_properties(&self, id: Option<ID>) -> Vec<PropertyGroup>;

	/// returns whether or not the property was updated
    fn update_property(&mut self, value: &Property) -> bool;
}
