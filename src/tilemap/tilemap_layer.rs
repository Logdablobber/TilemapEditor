use std::{ cell::RefCell, rc::Rc };

use dyn_clone::DynClone;
use iced::{ Rectangle, Renderer };
use serde::{ Deserialize, Serialize };

use crate::{
    tile_selection::TileSelection,
    tilemap::{
        layer_definition::LayerDefinitionCollection,
        layers::tile_layer::TileLayer,
        object_definition::ObjectDefinitionCollection,
    },
    tilesets::tileset_collection::TilesetCollection,
    utils::id::ID,
    widgets::tilemap_canvas::TilemapState,
};

#[typetag::serde(tag = "type")]
pub trait Layer: std::fmt::Debug + std::any::Any + DynClone {
	fn as_any(&self) -> &dyn std::any::Any;

	fn as_any_mut(&mut self) -> &mut dyn std::any::Any;

    fn init(
        &mut self,
		id: ID,
        layer_defs: &Rc<RefCell<LayerDefinitionCollection>>,
        obj_defs: &Rc<RefCell<ObjectDefinitionCollection>>
    );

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

	fn is_tile_layer(&self) -> bool;

	fn is_object_layer(&self) -> bool;
}

dyn_clone::clone_trait_object!(Layer);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TilemapLayer {
    #[serde(skip)]
    pub layer_defs: Rc<RefCell<LayerDefinitionCollection>>,

    pub id: ID,
    pub enabled: bool,
    #[allow(dead_code)]
    pub visible: bool,

    #[serde(flatten)]
    pub layer_data: Box<dyn Layer>,
}

impl TilemapLayer {
    pub fn init(
        &mut self,
        layer_defs: &Rc<RefCell<LayerDefinitionCollection>>,
        obj_defs: &Rc<RefCell<ObjectDefinitionCollection>>
    ) {
        self.layer_defs = layer_defs.clone();
        self.layer_data.init(self.id, &layer_defs, &obj_defs);
    }

    pub fn get_name(&self) -> Option<String> {
        let layer_defs = self.layer_defs.borrow();

        return layer_defs.get_layer_name(self.id).cloned();
    }

    pub fn is_tile_layer(&self) -> bool {
        self.layer_data.is_tile_layer()
    }

    pub fn tile_layer(&self) -> Option<&TileLayer> {
        if let Some(tile_layer) = self.layer_data.as_any().downcast_ref::<TileLayer>() {
            return Some(tile_layer);
        }
        None
    }

    pub fn tile_layer_mut(&mut self) -> Option<&mut TileLayer> {
        if let Some(tile_layer) = self.layer_data.as_any_mut().downcast_mut::<TileLayer>() {
            return Some(tile_layer);
        }
        None
    }

    pub fn is_object_layer(&self) -> bool {
        self.layer_data.is_object_layer()
    }
}