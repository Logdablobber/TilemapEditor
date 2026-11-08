use std::{ fmt::Debug, path::PathBuf, sync::Arc };

use iced::widget::image::Handle;
use serde::{ Deserialize, Serialize };

use crate::{ Message, utils::{file::FileConstraint, id::ID} };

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
	#[serde(skip)] File(Option<PathBuf>, Vec<FileConstraint<'static>>),
    #[serde(skip)] Image(Arc<Handle>),
}

unsafe impl Send for PropertyType {}
unsafe impl Sync for PropertyType {}

pub struct Property {
    pub name: String,
    pub value: PropertyType,
    pub on_modified: Option<Arc<dyn (Fn(PropertyType) -> Message) + Send + Sync>>,
}

impl Property {
    pub fn new(
        parent_id: ID,
        name: &str,
        value: PropertyType,
        on_modified: Option<Arc<dyn (Fn(ID, PropertyData) -> Message) + Sync + Send + 'static>>
    ) -> Self {
        let function = Self::get_on_modified(parent_id, name.to_string(), on_modified);

        Self { name: name.to_string(), value: value, on_modified: function }
    }

    fn get_on_modified(
        parent_id: ID,
        name: String,
        on_modified: Option<Arc<dyn (Fn(ID, PropertyData) -> Message) + Sync + Send + 'static>>
    ) -> Option<Arc<dyn (Fn(PropertyType) -> Message) + Sync + Send + 'static>> {
        if let Some(modified) = on_modified {
            return Some(
                Arc::new(move |new_value: PropertyType| {
                    modified(parent_id, PropertyData {
                        name: name.clone(),
                        value: new_value,
                        can_modify: false,
                    })
                })
            );
        }

        None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyData {
    pub name: String,
    pub value: PropertyType,
    #[serde(skip)]
    pub can_modify: bool,
}

unsafe impl Send for PropertyData {}
unsafe impl Sync for PropertyData {}

impl PropertyData {
    pub fn new(name: &'static str, value: PropertyType, can_modify: bool) -> Self {
        Self {
            name: name.to_string(),
            value: value,
            can_modify: can_modify,
        }
    }
}

impl PartialEq for PropertyData {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.value == other.value
    }
}

pub struct PropertyGroup {
    pub name: String,
    pub properties: Vec<Property>,
    pub open: bool,
    pub on_open_toggled: Box<dyn Fn() -> Message>,
}

impl PropertyGroup {
    pub fn new(
        name: &'static str,
        parent_id: ID,
        open: bool,
        property_data: Vec<PropertyData>,
        on_open_toggled: impl (Fn(ID, String) -> Message) + Send + 'static,
        on_property_modified: impl (Fn(ID, PropertyData) -> Message) + Send + Sync + 'static
    ) -> Self {
        let name_string = name.to_string();
        let name_string_clone = name_string.clone();

        let open_toggled = Box::new(move || {
            on_open_toggled(parent_id.clone(), name_string_clone.clone())
        });

        let property_modified = Arc::new(move |id, property| {
            on_property_modified(id, property)
        });

        let properties = property_data
            .into_iter()
            .map(|data| {
                Property::new(parent_id.clone(), &data.name, data.value, if data.can_modify {
                    Some(property_modified.clone())
                } else {
                    None
                })
            })
            .collect();

        Self {
            name: name_string,
            properties: properties,
            open: open,
            on_open_toggled: open_toggled,
        }
    }
}

pub trait HasProperties {
    fn get_properties(&self, id: Option<ID>) -> Vec<PropertyGroup>;

    /// returns whether or not the property was updated
    fn update_property(&mut self, value: &PropertyData) -> bool;

    fn toggle_group_open(&mut self, group: String);
}