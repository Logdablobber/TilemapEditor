use std::{ fmt::Display, sync::Arc };

use serde::{ Deserialize, Serialize };

use crate::{
    Message,
    log_err,
    tilemap::tilemap_layer::TilemapLayer,
    updating::dialog::{ DialogsEvent, LayerDialogEvent },
    utils::{ extensions::vec::reorder, id::ID },
    widgets::property_editor::property::{ HasProperties, Property, PropertyGroup, PropertyType },
};

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type")]
pub enum LayerType {
    #[default]
    None,
    #[serde(alias = "tileLayer")] TileLayer(TileLayerDefinition),
    #[serde(alias = "objectLayer")]
    ObjectLayer,
}

impl LayerType {
    pub fn is_same(&self, other: &TilemapLayer) -> bool {
        match self {
            LayerType::None => false,
            LayerType::TileLayer(_) => other.is_tile_layer(),
            LayerType::ObjectLayer => todo!(),
        }
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LayerDefinition {
    pub name: String,
    pub id: ID,
    #[serde(flatten)]
    pub layer_type: LayerType,
}

impl Display for LayerDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl HasProperties for LayerDefinition {
    fn get_properties(&self) -> Vec<PropertyGroup> {
        vec![PropertyGroup {
            name: "Layer".to_string(),
            properties: vec![
                Property::new(
                    self.id.clone(),
                    "Name",
                    PropertyType::String(self.name.clone()),
                    Some(
                        Box::new(|id, new_value| {
                            Message::Dialog(
                                DialogsEvent::UpdateDialog(
                                    Arc::new(LayerDialogEvent::UpdateProperty(id, new_value))
                                )
                            )
                        })
                    )
                ),
                Property::new(self.id.clone(), "Id", PropertyType::Uint(self.id.to_string()), None)
            ],
        }]
    }

    fn update_property(&mut self, value: &Property) {
        match value.name.as_str() {
            "Name" => {
                if let PropertyType::String(new_name) = &value.value {
                    self.name = new_name.clone();
                }
            }
            _ => { log_err!("Unknown layer property '{}'", value.name) }
        }
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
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

    pub fn get_layers(&self) -> &Vec<LayerDefinition> {
        &self.layers
    }

    pub fn set_layers(&mut self, layers: Vec<LayerDefinition>) {
        self.layers = layers;
    }

    pub fn reorder_layers(&mut self, order: &Vec<usize>) {
        self.layers.reorder(order);
    }

    pub fn count(&self) -> usize {
        self.layers.len()
    }
}

#[derive(Serialize, Debug, Default, Deserialize, Clone, Copy, PartialEq, Eq)]
pub struct TileLayerDefinition {
    pub tile_width: usize,
    pub tile_height: usize,
}
