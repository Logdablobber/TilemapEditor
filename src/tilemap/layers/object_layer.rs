use std::{ cell::RefCell, rc::Rc };

use iced::{
    Color,
    Point,
    Rectangle,
    Size,
    advanced::{ Renderer, graphics::geometry::Renderer as _ },
    widget::canvas,
};
use serde::{ Deserialize, Serialize };

use crate::{
    tilemap::{
        layer_definition::LayerDefinitionCollection,
        object_definition::ObjectDefinitionCollection,
        tilemap_layer::Layer,
    },
    tilesets::tileset_collection::TilesetCollection,
    utils::id::ID,
    widgets::{ property_editor::property::PropertyData, tilemap_canvas::TilemapState },
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(tag = "type")]
pub enum TilemapObject {
    #[default]
    None,
    Templated(TemplatedObject),
    Anonymous(AnonymousObject),
}

impl TilemapObject {
    pub fn get_rect(&self, obj_defs: &Rc<RefCell<ObjectDefinitionCollection>>) -> Rectangle {
        match self {
            TilemapObject::None => panic!("None object doesn't have a rect"),
            TilemapObject::Anonymous(anonymous) => {
                Rectangle::new(
                    Point::new(anonymous.x as f32, anonymous.y as f32),
                    Size::new(anonymous.width as f32, anonymous.height as f32)
                )
            }
            TilemapObject::Templated(templated) => {
                let objs = obj_defs.borrow();
                let template = objs.get_obj(templated.template_id).unwrap();

                Rectangle::new(
                    Point::new(templated.x as f32, templated.y as f32),
                    Size::new(template.width as f32, template.height as f32)
                )
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct TemplatedObject {
    pub template_id: ID,
    pub id: ID,
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AnonymousObject {
    id: ID,
    name: String,
    x: i32,
    y: i32,
    width: usize,
    height: usize,
    properties: Vec<PropertyData>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ObjectLayer {
    #[serde(skip)]
    layer_defs: Rc<RefCell<LayerDefinitionCollection>>,
    #[serde(skip)]
    obj_defs: Rc<RefCell<ObjectDefinitionCollection>>,
    #[serde(skip)]
    id: ID,

    pub data: Vec<TilemapObject>,
}

impl PartialEq for ObjectLayer {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.data == other.data
    }
}

impl ObjectLayer {
    pub fn new() -> Self {
        Self {
            data: vec![],
            ..Default::default()
        }
    }
}

#[typetag::serde]
impl Layer for ObjectLayer {
	fn as_any(&self) -> &dyn std::any::Any {
        self
    }

	fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn init(
        &mut self,
        id: ID,
        layer_defs: &Rc<RefCell<LayerDefinitionCollection>>,
        obj_defs: &Rc<RefCell<ObjectDefinitionCollection>>
    ) {
        self.id = id;
        self.layer_defs = layer_defs.clone();
        self.obj_defs = obj_defs.clone();
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        _state: &TilemapState,
        _tilesets: &TilesetCollection,
        _selected_layer: bool,
        _tile_selection: &crate::tile_selection::TileSelection,
        editing_world: bool,
        viewport: &Rectangle
    ) {
        if editing_world {
            return;
        }

        renderer.with_layer(*viewport, |renderer| {
            let mut frame = canvas::Frame::new(renderer, viewport.size());

            for obj in &self.data {
                // TODO: Make each rect have its own color
                // TODO: Draw obj properties
                let rect = obj.get_rect(&self.obj_defs);

                frame.fill_rectangle(rect.position(), rect.size(), Color::WHITE);
            }

            renderer.draw_geometry(frame.into_geometry());
        });
    }

    fn is_tile_layer(&self) -> bool {
        false
    }

    fn is_object_layer(&self) -> bool {
        true
    }
}
