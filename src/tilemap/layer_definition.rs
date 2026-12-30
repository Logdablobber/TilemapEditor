use std::{ fmt::Display, sync::Arc };

use serde::{ Deserialize, Serialize };
use smart_default::SmartDefault;

use crate::{
    Message,
    tilemap::tilemap_layer::TilemapLayer,
    updating::dialog::DialogsEvent,
    utils::{ extensions::vec::{ find_pop as _, reorder }, id::ID },
    widgets::{
        dialogs::layer_dialog::LayerDialogEvent,
        property_editor::property::{
            HasProperties,
            Property,
            PropertyData,
            PropertyEvent,
            PropertyGroup,
            PropertyValue::{ self, Size },
        },
    },
};

// TODO: Update this to use enum dispatch?
// I had tried this before, but it was causing issues.
// maybe I'll try again /shrug
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type")]
pub enum LayerType {
    #[default]
    None,
    #[serde(alias = "tileLayer")] TileLayer(TileLayerDefinition),
    #[serde(alias = "objectLayer")] ObjectLayer(ObjectLayerDefinition),
}

impl LayerType {
    pub fn is_same(&self, other: &TilemapLayer) -> bool {
        match self {
            LayerType::None => false,
            LayerType::TileLayer(_) => other.is_tile_layer(),
            LayerType::ObjectLayer(_) => other.is_object_layer(),
        }
    }
}

impl HasProperties for LayerType {
    fn get_id(&self) -> ID {
        unimplemented!("This shouldn't be iterated over...")
    }

    fn get_properties(&self, override_id: Option<ID>) -> Vec<PropertyGroup> {
        match self {
            LayerType::None => { vec![] }
            LayerType::TileLayer(tile_layer) => tile_layer.get_properties(override_id),
            LayerType::ObjectLayer(obj_layer) => obj_layer.get_properties(override_id),
        }
    }

    fn update_property(&mut self, value: &PropertyData) -> bool {
        match self {
            LayerType::None => { false }
            LayerType::TileLayer(tile_layer) => tile_layer.update_property(value),
            LayerType::ObjectLayer(obj_layer) => obj_layer.update_property(value),
        }
    }

    fn toggle_group_open(&mut self, group: Box<str>) {
        match self {
            LayerType::None => {}
            LayerType::TileLayer(tile_layer) => tile_layer.toggle_group_open(group),
            LayerType::ObjectLayer(obj_layer) => obj_layer.toggle_group_open(group),
        }
    }
}

#[derive(Debug, SmartDefault, Clone, Serialize, Deserialize, PartialEq)]
pub struct LayerDefinition {
    pub name: Box<str>,
    pub id: ID,
    #[serde(flatten)]
    pub layer_type: LayerType,
    pub properties: Vec<PropertyData>,
    #[serde(skip)]
    #[default(true)]
    main_properties_open: bool,
    #[serde(skip)]
    #[default(true)]
    custom_properties_open: bool,
    #[serde(skip)]
    #[default(false)]
    editing_properties: bool,
}

impl LayerDefinition {
    pub fn new(
        name: Box<str>,
        id: ID,
        layer_type: LayerType,
        properties: Vec<PropertyData>
    ) -> Self {
        Self { name, id, layer_type, properties, ..Default::default() }
    }

    fn property_event(event: PropertyEvent) -> Message {
        Message::Dialog(DialogsEvent::UpdateDialog(Arc::new(LayerDialogEvent::Property(event))))
    }
}

impl Display for LayerDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl HasProperties for LayerDefinition {
    fn get_id(&self) -> ID {
        self.id.clone()
    }

    fn get_properties(&self, _override_id: Option<ID>) -> Vec<PropertyGroup> {
        let mut properties = vec![
            PropertyGroup::new(
                "Layer",
                self.id.clone(),
                self.main_properties_open,
                false,
                false,
                vec![
                    PropertyData::new("Name", PropertyValue::String(self.name.clone()), true),
                    PropertyData::new(
                        "Id",
                        PropertyValue::Uint(self.id.to_string().into_boxed_str()),
                        false
                    )
                ],
                Self::property_event
            )
        ];

        properties.append(&mut self.layer_type.get_properties(Some(self.id)));

        properties.push(
            PropertyGroup::new(
                "Properties",
                self.id.clone(),
                self.custom_properties_open,
                true,
                self.editing_properties,
                self.properties.clone(),
                Self::property_event
            )
        );

        properties
    }

    fn update_property(&mut self, value: &PropertyData) -> bool {
        match value.name.as_ref() {
            "Name" => {
                if let PropertyValue::String(new_name) = &value.value {
                    self.name = new_name.clone();
                    return true;
                }
            }
            _ => {
                if self.layer_type.update_property(value) {
                    return true;
                }

                let property_maybe = self.properties
                    .iter_mut()
                    .find(|item| { item.id == value.id });

                if let Some(property) = property_maybe {
                    property.value = value.value.clone();
                    return true;
                }
            }
        }

        return false;
    }

    fn toggle_group_open(&mut self, group: Box<str>) {
        match group.as_ref() {
            "Layer" => {
                self.main_properties_open = !self.main_properties_open;
            }
            "Properties" => {
                self.custom_properties_open = !self.custom_properties_open;
            }
            _ => self.layer_type.toggle_group_open(group),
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

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct LayerDefinitionCollection {
    #[serde(alias = "layerDefinitions")]
    layers: Vec<LayerDefinition>,
}

impl LayerDefinitionCollection {
    pub fn new() -> Self {
        Self {
            layers: vec![],
        }
    }

    pub fn get_layer_name(&self, id: ID) -> Option<&str> {
        self.layers.iter().find_map(|layer| {
            if layer.id == id {
                return Some(layer.name.as_ref());
            }
            None
        })
    }

    #[inline]
    pub fn get_layer(&self, index: usize) -> &LayerDefinition {
        &self.layers[index]
    }

    pub fn get_layer_by_id(&self, id: ID) -> Option<&LayerDefinition> {
        self.layers.iter().find_map(|layer| {
            if layer.id == id {
                return Some(layer);
            }
            None
        })
    }

    #[inline]
    pub fn get_layers(&self) -> &Vec<LayerDefinition> {
        &self.layers
    }

    #[inline]
    pub fn set_layers(&mut self, layers: Vec<LayerDefinition>) {
        self.layers = layers;
    }

    pub fn reorder_layers(&mut self, order: &Vec<usize>) {
        self.layers.reorder(order);
    }

    #[inline]
    pub fn count(&self) -> usize {
        self.layers.len()
    }
}

#[derive(Serialize, Debug, SmartDefault, Deserialize, Clone, Copy, PartialEq, Eq)]
pub struct TileLayerDefinition {
    pub tile_width: usize,
    pub tile_height: usize,

    #[serde(skip)]
    #[default(true)]
    properties_open: bool,
}

impl TileLayerDefinition {
    pub fn new(tile_width: usize, tile_height: usize) -> Self {
        Self {
            tile_width: tile_width,
            tile_height: tile_height,
            ..Default::default()
        }
    }
}

impl HasProperties for TileLayerDefinition {
    fn get_id(&self) -> ID {
        unimplemented!("This shouldn't be iterated over...")
    }

    fn get_properties(&self, override_id: Option<ID>) -> Vec<PropertyGroup> {
        vec![
            PropertyGroup::new(
                "Tile Layer",
                override_id.unwrap(),
                self.properties_open,
                false,
                false,
                vec![
                    PropertyData::new(
                        "Tile Size",
                        Size(
                            self.tile_width.to_string().into_boxed_str(),
                            self.tile_height.to_string().into_boxed_str()
                        ),
                        true
                    )
                ],
                LayerDefinition::property_event
            )
        ]
    }

    fn update_property(&mut self, value: &PropertyData) -> bool {
        match value.name.as_ref() {
            "Tile Size" if let PropertyValue::Size(width, height) = &value.value => {
                self.tile_width = width.parse().unwrap_or_default();
                self.tile_height = height.parse().unwrap_or_default();
                return true;
            }
            _ => {}
        }

        return false;
    }

    fn toggle_group_open(&mut self, group: Box<str>) {
        if group.as_ref() == "Tile Layer" {
            self.properties_open = !self.properties_open;
        }
    }
}

#[derive(Serialize, Debug, SmartDefault, Deserialize, Clone, Copy, PartialEq, Eq)]
pub struct ObjectLayerDefinition {
    #[serde(skip)]
    #[default(true)]
    properties_open: bool,
}

impl ObjectLayerDefinition {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
}

impl HasProperties for ObjectLayerDefinition {
    fn get_id(&self) -> ID {
        unimplemented!("This shouldn't be iterated over...")
    }

    fn get_properties(&self, override_id: Option<ID>) -> Vec<PropertyGroup> {
        vec![
            PropertyGroup::new(
                "Object Layer",
                override_id.unwrap(),
                self.properties_open,
                false,
                false,
                vec![PropertyData::new("Todo", PropertyValue::String("Todo".into()), false)],
                LayerDefinition::property_event
            )
        ]
    }

	// TODO
    fn update_property(&mut self, value: &PropertyData) -> bool {
        match value.name.as_ref() {
            _ => {}
        }

        return false;
    }

    fn toggle_group_open(&mut self, group: Box<str>) {
        if group.as_ref() == "Object Layer" {
            self.properties_open = !self.properties_open;
        }
    }
}
