use std::{ cell::RefCell, rc::Rc };

use iced::{ Point, Rectangle, Size };
use serde::{ Deserialize, Serialize };
use smart_default::SmartDefault;

use crate::{
    Message,
    tile_selection::TileSelectionPoint,
    tilemap::{
        layer_definition::{ LayerDefinitionCollection, LayerType },
        layers::{ object_layer::ObjectLayer, tile_layer::TileLayer },
        object_definition::ObjectDefinitionCollection,
        tilemap_layer::TilemapLayer,
    },
    updating::tilemap::TilemapEvent,
    utils::{ extensions::vec::find_pop, id::ID },
    widgets::{
        property_editor::property::{
            HasProperties,
            Property,
            PropertyData,
            PropertyEvent,
            PropertyGroup,
            PropertyValue,
        },
        tilemap_canvas::ResizeDrag,
    },
};

#[derive(Debug, SmartDefault, Clone, Serialize, Deserialize)]
pub struct Tilemap {
    pub name: Box<str>,
    pub id: ID,
    pub x: i32,
    pub y: i32,
    pub width: usize,
    pub height: usize,
    pub depth: i32, // TODO: Implement
    pub layers: Vec<TilemapLayer>,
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

impl Tilemap {
    pub fn new(
        name: Box<str>,
        id: ID,
        x: i32,
        y: i32,
        width: usize,
        height: usize,
        depth: i32,
        layers: Vec<TilemapLayer>,
        properties: Vec<PropertyData>
    ) -> Self {
        Self {
            name,
            id,
            x,
            y,
            width,
            height,
            depth,
            layers,
            properties,
            ..Default::default()
        }
    }

    pub fn init(
        &mut self,
        layer_defs: &Rc<RefCell<LayerDefinitionCollection>>,
        obj_defs: &Rc<RefCell<ObjectDefinitionCollection>>
    ) {
        for layer in &mut self.layers {
            layer.init(layer_defs, obj_defs);
        }
    }

    pub fn get_layer(&self, id: ID) -> Option<&TilemapLayer> {
        self.layers.iter().find(|x| x.id == id)
    }

    pub fn get_layer_mut(&mut self, id: ID) -> Option<&mut TilemapLayer> {
        self.layers.iter_mut().find(|x| x.id == id)
    }

    pub fn get_layer_by_index(&self, index: usize) -> Option<&TilemapLayer> {
        self.layers.get(index)
    }

    pub fn contains(&self, id: ID) -> bool {
        self.get_layer(id).is_some()
    }

    pub fn update_layers(
        &mut self,
        layer_defs: &Rc<RefCell<LayerDefinitionCollection>>,
        obj_defs: &Rc<RefCell<ObjectDefinitionCollection>>
    ) {
        let new_layer_defs = layer_defs.borrow();
        let layer_count = new_layer_defs.count();

        let mut new_layers = Vec::with_capacity(layer_count);

        for i in 0..layer_count {
            let layer_def = new_layer_defs.get_layer(i);

            if
                let Some(existing_layer) = self.layers.find_pop(
                    |layer: &TilemapLayer| layer.id == layer_def.id
                ) &&
                layer_def.layer_type.is_same(&existing_layer)
            {
                new_layers.push(existing_layer.clone());
            } else {
                let mut layer = TilemapLayer {
                    layer_defs: layer_defs.clone(),
                    id: layer_def.id,
                    enabled: true,
                    visible: true,

                    layer_data: match layer_def.layer_type {
                        LayerType::None => panic!("Added non-existent layer"),
                        LayerType::TileLayer(tile_layer) => {
                            let cols = (
                                (self.width as f32) / (tile_layer.tile_width as f32)
                            ).ceil() as usize;
                            let rows = (
                                (self.height as f32) / (tile_layer.tile_height as f32)
                            ).ceil() as usize;

                            Box::new(TileLayer::new(cols, rows))
                        }
                        LayerType::ObjectLayer(_obj_layer) => { Box::new(ObjectLayer::new()) }
                    },
                };

                layer.init(layer_defs, obj_defs);

                new_layers.push(layer);
            }
        }

        self.layers = new_layers;
    }

    pub fn update_size(&mut self, anchor: ResizeDrag, new_pos: Point, new_size: Size) {
        self.x = new_pos.x as i32;
        self.y = new_pos.y as i32;

        self.width = new_size.width as usize;
        self.height = new_size.height as usize;

        if matches!(anchor, ResizeDrag::None | ResizeDrag::Center) {
            return;
        }

        for layer in &mut self.layers {
            if let Some(tile_layer) = layer._as_mut::<TileLayer>() {
                tile_layer.update_size(anchor, new_size);
            }
        }
    }

    pub fn get_rect(&self) -> Rectangle {
        Rectangle::new(
            Point::new(self.x as f32, self.y as f32),
            Size::new(self.width as f32, self.height as f32)
        )
    }

    pub fn get_tiles(
        &mut self,
        layer_id: ID,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        replace: Option<u32>
    ) -> Option<Vec<TileSelectionPoint>> {
        let layer_maybe = self.get_layer_mut(layer_id);

        if let Some(layer) = layer_maybe && let Some(tile_layer) = layer._as_mut::<TileLayer>() {
            return Some(tile_layer.get_tiles(x, y, width, height, replace));
        }

        None
    }

    fn property_event(event: PropertyEvent) -> Message {
        Message::Tilemap(TilemapEvent::Property(event))
    }
}

impl HasProperties for Tilemap {
    fn get_id(&self) -> ID {
        self.id.clone()
    }

    fn get_properties(&self, _override_id: Option<ID>) -> Vec<PropertyGroup> {
        vec![
            PropertyGroup::new(
                "Map Properties",
                self.id.clone(),
                self.main_properties_open,
                false,
                false,
                vec![
                    PropertyData::new("Name", PropertyValue::String(self.name.clone()), true),
                    PropertyData::new(
                        "Id",
                        PropertyValue::String(self.id.to_string().into_boxed_str()),
                        false
                    ),
                    PropertyData::new(
                        "Position",
                        PropertyValue::Point(
                            self.x.to_string().into_boxed_str(),
                            self.y.to_string().into_boxed_str()
                        ),
                        true
                    ),
                    PropertyData::new(
                        "Depth",
                        PropertyValue::Int(self.depth.to_string().into_boxed_str()),
                        true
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
            "Position" if let PropertyValue::Point(x, y) = &value.value => {
                self.x = x.parse().unwrap_or_default();
                self.y = y.parse().unwrap_or_default();
                return true;
            }
            "Depth" if let PropertyValue::Int(depth) = &value.value => {
                self.depth = depth.parse().unwrap_or_default();
                return true;
            }
            "Size" if let PropertyValue::Size(width, height) = &value.value => {
                self.width = width.parse().unwrap_or_default();
                self.height = height.parse().unwrap_or_default();
                return true;
            }
            _ => {
                let property_maybe = self.properties
                    .iter_mut()
                    .find(|property| property.id == value.id);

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
            "Map Properties" => {
                self.main_properties_open = !self.main_properties_open;
            }
            "Properties" => {
                self.custom_properties_open = !self.main_properties_open;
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
