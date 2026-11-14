use std::{ fmt::Display, sync::Arc };

use linked_hash_map::LinkedHashMap;
use serde::{ Deserialize, Serialize };
use smart_default::SmartDefault;

use crate::{
    Message,
    updating::dialog::DialogsEvent,
    utils::{ extensions::linked_hash_map::reorder as _, id::ID },
    widgets::{
        dialogs::object_dialog::ObjectDialogEvent,
        property_editor::property::{ HasProperties, PropertyData, PropertyGroup, PropertyType },
    },
};

#[derive(Serialize, Deserialize, Debug, SmartDefault, Clone)]
pub struct ObjectDefinition {
    pub name: String,
    pub id: ID,
    pub width: usize,
    pub height: usize,
    pub properties: Vec<PropertyData>,
    #[serde(skip)]
    #[default(true)]
    properties_open: bool,
    #[serde(skip)]
    #[default(true)]
    custom_properties_open: bool,
}

impl ObjectDefinition {
    pub fn new(name: impl Into<String>, id: ID, width: usize, height: usize) -> Self {
        Self {
            name: name.into(),
            id: id,
            width: width,
            height: height,
            properties: vec![],
            ..Default::default()
        }
    }

    fn on_modified(id: ID, property: PropertyData) -> Message {
        Message::Dialog(
            DialogsEvent::UpdateDialog(Arc::new(ObjectDialogEvent::UpdateProperty(id, property)))
        )
    }

    fn on_open_toggled(id: ID, group: String) -> Message {
        Message::Dialog(
            DialogsEvent::UpdateDialog(Arc::new(ObjectDialogEvent::ToggleOpened(id, group)))
        )
    }
}

impl Display for ObjectDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl HasProperties for ObjectDefinition {
    fn get_properties(&self, _id: Option<ID>) -> Vec<PropertyGroup> {
        vec![
            PropertyGroup::new(
                "Object Template",
                self.id.clone(),
                self.properties_open,
                vec![
                    PropertyData::new("Name", PropertyType::String(self.name.clone()), true),
                    PropertyData::new("ID", PropertyType::String(self.id.to_string()), false),
                    PropertyData::new(
                        "Size",
                        PropertyType::Size(self.width.to_string(), self.height.to_string()),
                        true
                    )
                ],
                Self::on_open_toggled,
                Self::on_modified
            ),
            PropertyGroup::new(
                "Properties",
                self.id.clone(),
                self.custom_properties_open,
                self.properties.clone(),
                Self::on_open_toggled,
                Self::on_modified
            )
        ]
    }

    fn update_property(&mut self, value: &PropertyData) -> bool {
        match value.name.as_str() {
            "Name" if let PropertyType::String(name) = &value.value => {
                self.name = name.clone();
                return true;
            }
            "Size" if let PropertyType::Size(width, height) = &value.value => {
                self.width = width.parse().unwrap();
                self.height = height.parse().unwrap();
                return true;
            }
            _ => {
                if
                    let Some(property) = self.properties
                        .iter_mut()
                        .find(|prop| prop.name == value.name)
                {
                    property.value = value.value.clone();
                    return true;
                }

                return false;
            }
        }
    }

    fn toggle_group_open(&mut self, group: String) {
        match group.as_str() {
			"Object Template" => {
				self.properties_open = !self.properties_open;
			}
			"Properties" => {
				self.custom_properties_open = !self.custom_properties_open;
			}
			_ => {}
		}
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(into = "Vec<ObjectDefinition>")]
#[serde(from = "Vec<ObjectDefinition>")]
pub struct ObjectDefinitionCollection {
    objs: LinkedHashMap<ID, ObjectDefinition>,
}

impl ObjectDefinitionCollection {
    #[inline]
    pub fn add_obj(&mut self, obj: ObjectDefinition) {
        self.objs.insert(obj.id, obj);
    }

	#[inline]
    pub fn get_obj(&self, id: ID) -> Option<&ObjectDefinition> {
        self.objs.get(&id)
    }

	#[inline]
    pub fn get_obj_by_index(&self, index: usize) -> &ObjectDefinition {
        self.get_objs()[index]
    }

    pub fn set_objs(&mut self, objs: Vec<ObjectDefinition>) {
        self.objs.clear();

        for obj in objs {
            self.objs.insert(obj.id.clone(), obj);
        }
    }

	#[inline]
	pub fn get_objs(&self) -> Vec<&ObjectDefinition> {
		self.objs.values().by_ref().collect()
	}

    pub fn reorder_objs(&mut self, new_order: &Vec<usize>) {
        self.objs.reorder(new_order);
    }

	#[inline]
	pub fn contains(&self, id: &ID) -> bool {
		self.objs.contains_key(id)
	}

	#[inline]
	pub fn len(&self) -> usize {
		self.objs.len()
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
