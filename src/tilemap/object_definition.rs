use std::{ fmt::Display, sync::Arc };

use linked_hash_map::LinkedHashMap;
use serde::{ Deserialize, Serialize };
use smart_default::SmartDefault;

use crate::{
    Message,
    updating::dialog::DialogsEvent,
    utils::{ extensions::{ linked_hash_map::reorder as _, vec::find_pop as _ }, id::ID },
    widgets::{
        dialogs::object_dialog::ObjectDialogEvent,
        property_editor::property::{
            HasProperties,
            PropertyData,
            PropertyEvent,
            PropertyGroup,
            PropertyValue,
        },
    },
};

#[derive(Serialize, Deserialize, Debug, SmartDefault, Clone)]
pub struct ObjectDefinition {
    pub name: Box<str>,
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
    #[serde(skip)]
    #[default(false)]
    editing_properties: bool,
}

impl ObjectDefinition {
    pub fn new(name: &str, id: ID, width: usize, height: usize) -> Self {
        Self {
            name: name.into(),
            id: id,
            width: width,
            height: height,
            properties: vec![],
            ..Default::default()
        }
    }

    fn property_event(event: PropertyEvent) -> Message {
        Message::Dialog(DialogsEvent::UpdateDialog(Arc::new(ObjectDialogEvent::Property(event))))
    }
}

impl Display for ObjectDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl HasProperties for ObjectDefinition {
    fn get_id(&self) -> ID {
        self.id.clone()
    }

    fn get_properties(&self, _id: Option<ID>) -> Vec<PropertyGroup> {
        vec![
            PropertyGroup::new(
                "Object Template",
                self.id.clone(),
                self.properties_open,
                false,
                false,
                vec![
                    PropertyData::new("Name", PropertyValue::String(self.name.clone()), true),
                    PropertyData::new(
                        "ID",
                        PropertyValue::String(self.id.to_string().into_boxed_str()),
                        false
                    ),
                    PropertyData::new(
                        "Size",
                        PropertyValue::Size(
                            self.width.to_string().into_boxed_str(),
                            self.height.to_string().into_boxed_str()
                        ),
                        true
                    )
                ],
                Self::property_event
            ),
            PropertyGroup::new(
                "Properties",
                self.id.clone(),
                self.custom_properties_open,
                true,
                self.editing_properties,
                self.properties.clone(),
                Self::property_event
            )
        ]
    }

    fn update_property(&mut self, value: &PropertyData) -> bool {
        match value.name.as_ref() {
            "Name" if let PropertyValue::String(name) = &value.value => {
                self.name = name.clone();
                return true;
            }
            "Size" if let PropertyValue::Size(width, height) = &value.value => {
                self.width = width.parse().unwrap();
                self.height = height.parse().unwrap();
                return true;
            }
            _ => {
                if
                    let Some(property) = self.properties
                        .iter_mut()
                        .find(|prop| prop.id == value.id)
                {
                    property.value = value.value.clone();
                    return true;
                }

                return false;
            }
        }
    }

    fn toggle_group_open(&mut self, group: Box<str>) {
        match group.as_ref() {
            "Object Template" => {
                self.properties_open = !self.properties_open;
            }
            "Properties" => {
                self.custom_properties_open = !self.custom_properties_open;
            }
            _ => {}
        }
    }

	fn enable_editing(&mut self, group: Box<str>) {
		if group.as_ref() != "Properties" {
			return;
		}

		self.editing_properties = true;
	}

	fn disable_editing(&mut self, group: Box<str>) {
		if group.as_ref() != "Properties" {
			return;
		}

		self.editing_properties = false;
	}

	fn reset_editing(&mut self) {
		self.editing_properties = false;
	}

    fn add_property(&mut self, group: Box<str>, value: &PropertyData) {
        if group.as_ref() != "Properties" {
            return;
        }

        self.properties.push(value.clone());
    }

    fn rename_property(&mut self, group: Box<str>, prop_id: &ID, new_name: Box<str>) {
        if group.as_ref() != "Properties" {
            return;
        }

        let property_maybe = self.properties.iter_mut().find(|prop| prop.id == *prop_id);

        if let Some(property) = property_maybe {
            property.name = new_name;
        }
    }

    fn remove_property(&mut self, group: Box<str>, prop_id: &ID) {
        if group.as_ref() != "Properties" {
            return;
        }

        let _ = self.properties.find_pop(|prop| prop.id == *prop_id);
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
