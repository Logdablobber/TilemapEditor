use std::{ cell::RefCell, rc::Rc };

use iced::{ Rectangle, Renderer };
use serde::{ Deserialize, Serialize };

use crate::{
    tile_selection::TileSelection,
    tilemap::{
        layer_definition::LayerDefinitionCollection,
        layers::{ object_layer::ObjectLayer, tile_layer::TileLayer },
        object_definition::ObjectDefinitionCollection,
    },
    tilesets::tileset_collection::TilesetCollection,
    utils::id::ID,
    widgets::tilemap_canvas::TilemapState,
};

pub trait Layer {
    fn draw(
        &self,
        renderer: &mut Renderer,
        state: &TilemapState,
        tilesets: &TilesetCollection,
        selected_layer: bool,
        tile_selection: &TileSelection,
        editing_world: bool,
        viewport: &Rectangle
    );
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TilemapLayer {
    #[serde(skip)]
    pub layer_defs: Rc<RefCell<LayerDefinitionCollection>>,

    pub id: ID,
    pub enabled: bool,
    #[allow(dead_code)]
    pub visible: bool,

    #[serde(flatten)]
    pub layer_data: LayerData,
}

impl TilemapLayer {
    pub fn init(
        &mut self,
        layer_defs: &Rc<RefCell<LayerDefinitionCollection>>,
        obj_defs: &Rc<RefCell<ObjectDefinitionCollection>>
    ) {
        self.layer_defs = layer_defs.clone();

        match &mut self.layer_data {
            LayerData::None => {}
            LayerData::TileLayer(tile_layer) => {
                tile_layer.init(self.id, layer_defs.clone());
            }
            LayerData::ObjectLayer(obj_layer) => {
                obj_layer.init(self.id, layer_defs.clone(), obj_defs.clone());
            }
        }
    }

    pub fn get_name(&self) -> Option<String> {
        let layer_defs = self.layer_defs.borrow();

        return layer_defs.get_layer_name(self.id).cloned();
    }

    pub fn is_tile_layer(&self) -> bool {
        matches!(self.layer_data, LayerData::TileLayer(_))
    }

    pub fn tile_layer(&self) -> Option<&TileLayer> {
        if let LayerData::TileLayer(tile_layer) = &self.layer_data {
            return Some(tile_layer);
        }
        None
    }

    pub fn tile_layer_mut(&mut self) -> Option<&mut TileLayer> {
        if let LayerData::TileLayer(tile_layer) = &mut self.layer_data {
            return Some(tile_layer);
        }
        None
    }

    #[allow(dead_code)]
    pub fn is_object_layer(&self) -> bool {
        matches!(self.layer_data, LayerData::ObjectLayer(_))
    }
}

impl Layer for TilemapLayer {
    fn draw(
        &self,
        renderer: &mut Renderer,
        state: &TilemapState,
        tilesets: &TilesetCollection,
        selected_layer: bool,
        tile_selection: &TileSelection,
        editing_world: bool,
        viewport: &Rectangle
    ) {
        match self.layer_data {
            LayerData::None => {
                return;
            }
            LayerData::TileLayer(ref tile_layer) => {
                tile_layer.draw(
                    renderer,
                    state,
                    tilesets,
                    selected_layer,
                    tile_selection,
                    editing_world,
                    viewport
                );
            }
            LayerData::ObjectLayer(ref _obj_layer) => { todo!() }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(tag = "type")]
pub enum LayerData {
    #[default]
    None,
    #[serde(alias = "tileLayer")] TileLayer(TileLayer),
    #[serde(alias = "objLayer")] ObjectLayer(ObjectLayer),
}
