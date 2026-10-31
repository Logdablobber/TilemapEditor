use std::{ fmt::Display, sync::Arc };

use iced::wgpu::naga::SwizzleComponent::W;
use serde::{ Deserialize, Serialize };

use crate::{
    Message,
    log_err,
    tilemap::tilemap_layer::TilemapLayer,
    updating::dialog::{ DialogsEvent, LayerDialogEvent },
    utils::{ extensions::vec::reorder, id::ID },
    widgets::property_editor::property::{
        HasProperties,
        Property,
        PropertyGroup,
        PropertyType::{ self, Size },
    },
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

impl HasProperties for LayerType {
    fn get_properties(&self, override_id: Option<ID>) -> Vec<PropertyGroup> {
        match self {
            LayerType::None => { vec![] }
            LayerType::TileLayer(tile_layer) => tile_layer.get_properties(override_id),
            LayerType::ObjectLayer => todo!(),
        }
    }

    fn update_property(&mut self, value: &Property) -> bool {
        match self {
            LayerType::None => { false }
            LayerType::TileLayer(tile_layer) => tile_layer.update_property(value),
            LayerType::ObjectLayer => todo!(),
        }
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct LayerDefinition {
    pub name: String,
    pub id: ID,
    #[serde(flatten)]
    pub layer_type: LayerType,
    pub properties: Vec<Property>,
}

impl Display for LayerDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl HasProperties for LayerDefinition {
    fn get_properties(&self, _override_id: Option<ID>) -> Vec<PropertyGroup> {
        let mut properties = vec![
            PropertyGroup {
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
                    Property::new(
                        self.id.clone(),
                        "Id",
                        PropertyType::Uint(self.id.to_string()),
                        None
                    )
                ],
            },
		];

		properties.append(&mut self.layer_type.get_properties(Some(self.id)));

		properties.push(PropertyGroup {
                name: "Properties".into(),
                properties: self.properties.clone(),
            });
		
		properties            
    }

    fn update_property(&mut self, value: &Property) -> bool {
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

impl HasProperties for TileLayerDefinition {
    fn get_properties(&self, override_id: Option<ID>) -> Vec<PropertyGroup> {
        vec![PropertyGroup {
            name: "Tile Layer".into(),
            properties: vec![
                Property::new(
                    override_id.unwrap(),
                    "Tile Size",
                    Size(self.tile_width.to_string(), self.tile_height.to_string()),
                    Some(
                        Box::new(|id, new_value| {
                            Message::Dialog(
                                DialogsEvent::UpdateDialog(
                                    Arc::new(LayerDialogEvent::UpdateProperty(id, new_value))
                                )
                            )
                        })
                    )
                )
            ],
        }]
    }

    fn update_property(&mut self, value: &Property) -> bool {
        match value.name.as_str() {
            "Tile Size" if let PropertyType::Size(width, height) = &value.value => {
                self.tile_width = width.parse().unwrap_or_default();
                self.tile_height = height.parse().unwrap_or_default();
				return true;
            }
            _ => {}
        }

		return false
    }
}
