use std::{ fmt::Display, sync::Arc };

use serde::{ Deserialize, Serialize };
use smart_default::SmartDefault;

use crate::{
    Message, tilemap::tilemap_layer::TilemapLayer, updating::dialog::DialogsEvent, utils::{ extensions::vec::reorder, id::ID }, widgets::{
        dialogs::layer_dialog::LayerDialogEvent,
        property_editor::property::{
            HasProperties,
            PropertyData,
            PropertyGroup,
            PropertyType::{ self, Size },
        },
    },
};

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

    fn toggle_group_open(&mut self, group: String) {
        match self {
            LayerType::None => {}
            LayerType::TileLayer(tile_layer) => tile_layer.toggle_group_open(group),
            LayerType::ObjectLayer(obj_layer) => obj_layer.toggle_group_open(group),
        }
    }
}

#[derive(Debug, SmartDefault, Clone, Serialize, Deserialize, PartialEq)]
pub struct LayerDefinition {
    pub name: String,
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
}

impl LayerDefinition {
    pub fn new(name: String, id: ID, layer_type: LayerType, properties: Vec<PropertyData>) -> Self {
        Self { name, id, layer_type, properties, ..Default::default() }
    }

    fn on_modified(id: ID, property: PropertyData) -> Message {
        Message::Dialog(
            DialogsEvent::UpdateDialog(Arc::new(LayerDialogEvent::UpdateProperty(id, property)))
        )
    }

    fn on_open_toggled(id: ID, group: String) -> Message {
        Message::Dialog(
            DialogsEvent::UpdateDialog(Arc::new(LayerDialogEvent::ToggleOpened(id, group)))
        )
    }
}

impl Display for LayerDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl HasProperties for LayerDefinition {
    fn get_properties(&self, _override_id: Option<ID>) -> Vec<PropertyGroup> {
        let mut properties = vec![
            PropertyGroup::new(
                "Layer",
                self.id.clone(),
                self.main_properties_open,
                vec![
                    PropertyData::new("Name", PropertyType::String(self.name.clone()), true),
                    PropertyData::new("Id", PropertyType::Uint(self.id.to_string()), false)
                ],
                Self::on_open_toggled,
                Self::on_modified
            )
        ];

        properties.append(&mut self.layer_type.get_properties(Some(self.id)));

        properties.push(
            PropertyGroup::new(
                "Properties",
                self.id.clone(),
                self.custom_properties_open,
                self.properties.clone(),
                Self::on_open_toggled,
                Self::on_modified
            )
        );

        properties
    }

    fn update_property(&mut self, value: &PropertyData) -> bool {
        match value.name.as_str() {
            "Name" => {
                if let PropertyType::String(new_name) = &value.value {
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
                    .find(|item| { item.name == value.name });

                if let Some(property) = property_maybe {
                    property.value = value.value.clone();
                    return true;
                }
            }
        }

        return false;
    }

    fn toggle_group_open(&mut self, group: String) {
        if group == "Layer" {
            self.main_properties_open = !self.main_properties_open;
        } else if group == "Properties" {
            self.custom_properties_open = !self.custom_properties_open;
        } else {
            self.layer_type.toggle_group_open(group);
        }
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

    pub fn get_layer_name(&self, id: ID) -> Option<&String> {
        self.layers.iter().find_map(|layer| {
            if layer.id == id {
                return Some(&layer.name);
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

    fn on_modified(id: ID, property: PropertyData) -> Message {
        Message::Dialog(
            DialogsEvent::UpdateDialog(Arc::new(LayerDialogEvent::UpdateProperty(id, property)))
        )
    }

    fn on_open_toggled(id: ID, group: String) -> Message {
        Message::Dialog(
            DialogsEvent::UpdateDialog(Arc::new(LayerDialogEvent::ToggleOpened(id, group)))
        )
    }
}

impl HasProperties for TileLayerDefinition {
    fn get_properties(&self, override_id: Option<ID>) -> Vec<PropertyGroup> {
        vec![
            PropertyGroup::new(
                "Tile Layer",
                override_id.unwrap(),
                self.properties_open,
                vec![
                    PropertyData::new(
                        "Tile Size",
                        Size(self.tile_width.to_string(), self.tile_height.to_string()),
                        true
                    )
                ],
                Self::on_open_toggled,
                Self::on_modified
            )
        ]
    }

    fn update_property(&mut self, value: &PropertyData) -> bool {
        match value.name.as_str() {
            "Tile Size" if let PropertyType::Size(width, height) = &value.value => {
                self.tile_width = width.parse().unwrap_or_default();
                self.tile_height = height.parse().unwrap_or_default();
                return true;
            }
            _ => {}
        }

        return false;
    }

    fn toggle_group_open(&mut self, group: String) {
        if group == "Tile Layer" {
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

    fn on_modified(id: ID, property: PropertyData) -> Message {
        Message::Dialog(
            DialogsEvent::UpdateDialog(Arc::new(LayerDialogEvent::UpdateProperty(id, property)))
        )
    }

    fn on_open_toggled(id: ID, group: String) -> Message {
        Message::Dialog(
            DialogsEvent::UpdateDialog(Arc::new(LayerDialogEvent::ToggleOpened(id, group)))
        )
    }
}

impl HasProperties for ObjectLayerDefinition {
    fn get_properties(&self, override_id: Option<ID>) -> Vec<PropertyGroup> {
        vec![
            PropertyGroup::new(
                "Object Layer",
                override_id.unwrap(),
                self.properties_open,
                vec![PropertyData::new("Todo", PropertyType::String("Todo".into()), false)],
                Self::on_open_toggled,
                Self::on_modified
            )
        ]
    }

    fn update_property(&mut self, value: &PropertyData) -> bool {
        match value.name.as_str() {
            _ => {}
        }

        return false;
    }

    fn toggle_group_open(&mut self, group: String) {
        if group == "Object Layer" {
            self.properties_open = !self.properties_open;
        }
    }
}
