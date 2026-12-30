use std::{ fmt::Debug, path::PathBuf, sync::Arc };

use derivative::Derivative;
use iced::widget::image::Handle;
use serde::{ Deserialize, Serialize };

use crate::{ Message, utils::{ file::FileConstraint, id::ID } };

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PropertyEvent {
    UpdateProperty(ID, PropertyData),
    ToggleOpened(ID, Box<str>),
    EnableEditing(ID, Box<str>),
    DisableEditing(ID, Box<str>),
	ResetEditing,
    AddProperty(ID, Box<str>, PropertyData),
    RenameProperty(ID, Box<str>, ID, Box<str>),
    RemoveProperty(ID, Box<str>, ID),
}

impl PropertyEvent {
    pub fn apply<'a, T: HasProperties + 'a>(&self, items: impl IntoIterator<Item = &'a mut T>) {
        match self {
            PropertyEvent::UpdateProperty(id, property) => {
                for item in items {
                    if item.get_id() == *id {
                        item.update_property(property);
                    }
                }
            }
            PropertyEvent::ToggleOpened(id, group) => {
                for item in items {
                    if item.get_id() == *id {
                        item.toggle_group_open(group.clone());
                    }
                }
            }
            PropertyEvent::EnableEditing(id, group) => {
                for item in items {
                    if item.get_id() == *id {
                        item.enable_editing(group.clone());
                    }
                }
            }
            PropertyEvent::DisableEditing(id, group) => {
                for item in items {
                    if item.get_id() == *id {
                        item.disable_editing(group.clone());
                    }
                }
            }
			PropertyEvent::ResetEditing => {
				for item in items {
					item.reset_editing();
				}
			}
            PropertyEvent::AddProperty(id, group, property) => {
                for item in items {
                    if item.get_id() == *id {
                        item.add_property(group.clone(), property);
                    }
                }
            }
            PropertyEvent::RenameProperty(id, group, prop_id, new_name) => {
                for item in items {
                    if item.get_id() == *id {
                        item.rename_property(group.clone(), prop_id, new_name.clone());
                    }
                }
            }
            PropertyEvent::RemoveProperty(id, group, prop_id) => {
                for item in items {
                    if item.get_id() == *id {
                        item.remove_property(group.clone(), prop_id);
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PropertyValue {
    None,
    Bool(bool),
    Int(Box<str>),
    Float(Box<str>),
    Uint(Box<str>),
    String(Box<str>),
    Point(Box<str>, Box<str>),
    Size(Box<str>, Box<str>),
    #[serde(skip)] File(Option<PathBuf>, Vec<FileConstraint<'static>>),
    #[serde(skip)] Image(Arc<Handle>),
}

unsafe impl Send for PropertyValue {}
unsafe impl Sync for PropertyValue {}

pub struct Property {
    pub name: Box<str>,
    pub parent_id: ID,
    pub id: ID,
    pub value: PropertyValue,
    pub property_update: Option<Arc<dyn (Fn(PropertyEvent) -> Message) + Sync + Send + 'static>>,
}

impl Property {
    pub fn new(
        parent_id: ID,
        name: &str,
        property_id: ID,
        value: PropertyValue,
        property_update: Option<Arc<dyn (Fn(PropertyEvent) -> Message) + Sync + Send + 'static>>
    ) -> Self {
        Self {
            name: name.into(),
            parent_id: parent_id,
            id: property_id,
            value: value,
            property_update: property_update,
        }
    }

    pub fn get_on_modified(
        &self
    ) -> Option<Box<dyn (Fn(PropertyValue) -> Message) + Sync + Send + 'static>> {
        self.property_update.clone().map(|func| {
            let name = self.name.clone();
            let id = self.id.clone();
            let parent_id = self.parent_id.clone();

            Box::new(move |new_value| {
                func(
                    PropertyEvent::UpdateProperty(
                        parent_id,
                        PropertyData::with_id(&name, id, new_value, false)
                    )
                )
            }) as Box<dyn (Fn(PropertyValue) -> Message) + Sync + Send + 'static>
        })
    }

    pub fn get_on_renamed(
        &self,
        group_name: &str
    ) -> Option<Box<dyn (Fn(String) -> Message) + Sync + Send + 'static>> {
        self.property_update.clone().map(|func| {
            let id = self.id.clone();
            let parent_id = self.parent_id.clone();
            let group_name: Box<str> = group_name.into();

            Box::new(move |new_name: String| {
                func(
                    PropertyEvent::RenameProperty(
                        parent_id,
                        group_name.clone(),
                        id,
                        new_name.into_boxed_str()
                    )
                )
            }) as Box<dyn (Fn(String) -> Message) + Sync + Send + 'static>
        })
    }

    pub fn get_on_removed(
        &self,
        group_name: &str
    ) -> Option<Box<dyn (Fn() -> Message) + Sync + Send + 'static>> {
        self.property_update.clone().map(|func| {
            let id = self.id.clone();
            let parent_id = self.parent_id.clone();
            let group_name: Box<str> = group_name.into();

            Box::new(move || {
                func(PropertyEvent::RemoveProperty(parent_id, group_name.clone(), id))
            }) as Box<dyn (Fn() -> Message) + Sync + Send + 'static>
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Derivative)]
#[derivative(PartialEq)]
pub struct PropertyData {
    pub name: Box<str>,
    pub id: ID,
    pub value: PropertyValue,
    #[serde(skip)]
    #[derivative(PartialEq = "ignore")]
    pub can_modify: bool,
}

unsafe impl Send for PropertyData {}
unsafe impl Sync for PropertyData {}

impl PropertyData {
    /// uses the name of the property as the [`ID`]
    pub fn new<'a>(name: &'a str, value: PropertyValue, can_modify: bool) -> Self {
        Self {
            name: name.into(),
            id: ID::from_string(name),
            value: value,
            can_modify: can_modify,
        }
    }

    pub fn with_id<'a>(name: &'a str, id: ID, value: PropertyValue, can_modify: bool) -> Self {
        Self {
            name: name.into(),
            id: id,
            value: value,
            can_modify: can_modify,
        }
    }
}

pub struct PropertyGroup {
    pub name: Box<str>,
    pub parent_id: ID,
    pub properties: Vec<Property>,
    pub open: bool,
    /// whether or not the user should be able to add items to this group
    pub is_extendable: bool,
    /// whether or not the properties are in editing mode; i.e. adding/removing/renaming
    pub editing_properties: bool,
    pub on_property_update: Arc<dyn Fn(PropertyEvent) -> Message>,
}

impl PropertyGroup {
    pub fn new(
        name: &'static str,
        parent_id: ID,
        open: bool,
        is_extendable: bool,
        editing_properties: bool,
        property_data: Vec<PropertyData>,
        property_event: impl (Fn(PropertyEvent) -> Message) + Send + Sync + 'static
    ) -> Self {
        let property_event: Arc<
            dyn (Fn(PropertyEvent) -> Message) + Sync + Send + 'static
        > = Arc::new(property_event);

        let properties = property_data
            .into_iter()
            .map(|data| {
                Property::new(parent_id.clone(), &data.name, data.id, data.value, if
                    data.can_modify
                {
                    Some(property_event.clone())
                } else {
                    None
                })
            })
            .collect();

        Self {
            name: name.to_string().into_boxed_str(),
            parent_id: parent_id,
            properties: properties,
            open: open,
            is_extendable: is_extendable,
            editing_properties: editing_properties,
            on_property_update: property_event,
        }
    }

    pub fn toggle_group_open(&self) -> Message {
        (self.on_property_update)(
            PropertyEvent::ToggleOpened(self.parent_id.clone(), self.name.clone())
        )
    }

    pub fn enable_editing(&self) -> Message {
        (self.on_property_update)(
            PropertyEvent::EnableEditing(self.parent_id.clone(), self.name.clone())
        )
    }

    pub fn disable_editing(&self) -> Message {
        (self.on_property_update)(
            PropertyEvent::DisableEditing(self.parent_id.clone(), self.name.clone())
        )
    }

    pub fn add_property(&self, property: PropertyData) -> Message {
        (self.on_property_update)(
            PropertyEvent::AddProperty(self.parent_id.clone(), self.name.clone(), property)
        )
    }

    pub fn rename_property(&self, id: ID, new_name: Box<str>) -> Message {
        (self.on_property_update)(
            PropertyEvent::RenameProperty(self.parent_id.clone(), self.name.clone(), id, new_name)
        )
    }

    pub fn remove_property(&self, id: ID) -> Message {
        (self.on_property_update)(
            PropertyEvent::RemoveProperty(self.parent_id.clone(), self.name.clone(), id)
        )
    }
}

pub trait HasProperties {
    fn get_id(&self) -> ID;

    fn get_properties(&self, id: Option<ID>) -> Vec<PropertyGroup>;

    /// returns whether or not the property was updated
    fn update_property(&mut self, value: &PropertyData) -> bool;

    fn toggle_group_open(&mut self, group: Box<str>);

    fn enable_editing(&mut self, _group: Box<str>) {
        unimplemented!("Cannot edit properties on this object (in enable editing)")
    }

    fn disable_editing(&mut self, _group: Box<str>) {
        unimplemented!("Cannot edit properties on this object (in disable editing)")
    }

	// TODO: Make it so clicking off also disables editing
	fn reset_editing(&mut self) {
        unimplemented!("Cannot edit properties on this object (in reset editing)")
    }

    fn add_property(&mut self, _group: Box<str>, _value: &PropertyData) {
        unimplemented!("Cannot add properties to this object")
    }

    fn rename_property(&mut self, _group: Box<str>, _prop_id: &ID, _new_name: Box<str>) {
        unimplemented!("Cannot rename properties of this object")
    }

    fn remove_property(&mut self, _group: Box<str>, _prop_id: &ID) {
        unimplemented!("Cannot remove properties from this object")
    }
}
