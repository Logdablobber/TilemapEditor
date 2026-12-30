use std::{ cell::RefCell, path::PathBuf, rc::Rc };

use iced::{ Point, Rectangle, Size, Task };
use serde::{ Deserialize, Serialize };
use smart_default::SmartDefault;

use crate::{
    Message,
    log_err,
    tile_selection::{ TileSelection, TileSelectionPoint },
    tilemap::{
        layer_definition::LayerDefinitionCollection,
        layers::tile_layer::TileLayer,
        object_definition::ObjectDefinitionCollection,
        tilemap::Tilemap,
    },
    tilesets::tileset_collection::TilesetCollection,
    updating::world::WorldEvent,
    utils::{ extensions::vec::find_pop as _, id::{ self, ID } },
    widgets::{
        property_editor::property::{
            HasProperties,
            Property,
            PropertyData,
            PropertyEvent,
            PropertyGroup,
            PropertyValue,
        },
        tilemap_canvas::TilemapCanvas,
    },
};

#[derive(Debug, SmartDefault, Clone, Serialize, Deserialize)]
pub struct TilemapWorld {
    pub name: Box<str>,
    pub id: ID,

    pub tilesets: TilesetCollection,
    pub layer_definitions: Rc<RefCell<LayerDefinitionCollection>>,
    #[serde(alias = "objectTemplates")]
    pub obj_templates: Rc<RefCell<ObjectDefinitionCollection>>,
    pub tilemaps: Vec<Tilemap>,

    pub properties: Vec<PropertyData>,

    #[serde(skip)]
    pub save_path: Option<PathBuf>,

    #[serde(skip)]
    #[default(true)]
    pub properties_open: bool,

    #[serde(skip)]
    #[default(true)]
    pub custom_properties_open: bool,
    #[serde(skip)]
    #[default(false)]
    pub editing_properties: bool,
}

impl TilemapWorld {
    pub fn new(width: usize, height: usize) -> Self {
        let tilemap = Tilemap::new(
            "0".into(),
            ID::unique(),
            0,
            0,
            width,
            height,
            0,
            vec![],
            vec![]
        );

        Self {
            name: "World".into(),
            tilemaps: vec![tilemap],
            id: ID::unique(),
            layer_definitions: Rc::new(RefCell::new(LayerDefinitionCollection::new())),
            tilesets: TilesetCollection::new(),
            save_path: None,
            ..Default::default()
        }
    }

    pub fn set_save_path(&mut self, path: PathBuf) -> &mut Self {
        let parent_path = path.parent().unwrap().to_path_buf();

        self.tilesets.update_save_file(self.save_path.as_ref(), &parent_path);

        self.save_path = Some(path.clone());

        let _ = std::env::set_current_dir(parent_path);

        self
    }

    pub fn init(&mut self) -> Task<Message> {
        for tilemap in &mut self.tilemaps {
            tilemap.init(&self.layer_definitions, &self.obj_templates);
        }

        self.tilesets.init_all()
    }

    // calculates the size of the world
    // tilemap positions can never be negative
    pub fn get_rect(&self) -> Rectangle {
        let mut world_left: i32 = 0;
        let mut world_right: i32 = 0;
        let mut world_bottom: i32 = 0;
        let mut world_top: i32 = 0;

        for tilemap in &self.tilemaps {
            // TODO: make this autodetect tile size
            let right = tilemap.x + (tilemap.width as i32);
            let bottom = tilemap.y + (tilemap.height as i32);

            if tilemap.x < world_left {
                world_left = tilemap.x;
            }

            if right > world_right {
                world_right = right;
            }

            if tilemap.y < world_top {
                world_top = tilemap.y;
            }

            if bottom > world_bottom {
                world_bottom = bottom;
            }
        }

        return Rectangle::new(
            Point::new(world_left as f32, world_top as f32),
            Size::new((world_right - world_left) as f32, (world_bottom - world_top) as f32)
        );
    }

    // TODO: Make this faster?
    pub fn get_map(&self, id: ID) -> Option<&Tilemap> {
        self.tilemaps.iter().find(|x| x.id == id)
    }

    pub fn get_map_mut(&mut self, id: ID) -> Option<&mut Tilemap> {
        self.tilemaps.iter_mut().find(|x| x.id == id)
    }

    pub fn set_tile(&mut self, map_id: ID, layer_id: ID, x: usize, y: usize, tile_id: u32) {
        let map = self.get_map_mut(map_id);

        if map.is_none() {
            return;
        }

        let map = map.unwrap();

        let layer = map.get_layer_mut(layer_id);

        if layer.is_none() {
            return;
        }

        let layer = layer.unwrap();

        if let Some(tile_layer) = layer._as_mut::<TileLayer>() {
            tile_layer.set_tile(x, y, tile_id);
        }
    }

    pub fn set_tiles(
        &mut self,
        map_id: ID,
        layer_id: ID,
        x: usize,
        y: usize,
        tiles: &TileSelection
    ) {
        let map = self.get_map_mut(map_id);

        if map.is_none() {
            return;
        }

        let map = map.unwrap();

        let layer = map.get_layer_mut(layer_id);

        if layer.is_none() {
            return;
        }

        let layer = layer.unwrap();

        if let Some(tile_layer) = layer._as_mut::<TileLayer>() {
            for tile in &tiles.selected_tiles {
                let x1 = tile.x + x;
                let y1 = tile.y + y;

                if x1 >= tile_layer.cols || y1 >= tile_layer.rows {
                    continue;
                }

                if !TilemapCanvas::is_in_selection(x1, y1, tiles) {
                    continue;
                }

                tile_layer.set_tile(x1, y1, tile.tile_id);
            }
        }
    }

    pub fn clear_tiles(
        &mut self,
        map_id: ID,
        layer_id: ID,
        x: usize,
        y: usize,
        width: usize,
        height: usize
    ) {
        let map = self.get_map_mut(map_id);

        if map.is_none() {
            return;
        }

        let map = map.unwrap();

        let layer = map.get_layer_mut(layer_id);

        if layer.is_none() {
            return;
        }

        let layer = layer.unwrap();

        if let Some(tile_layer) = layer._as_mut::<TileLayer>() {
            for y1 in y..y + height {
                for x1 in x..x + width {
                    tile_layer.set_tile(x1, y1, 0);
                }
            }
        }
    }

    // updates layers on all maps based on layer definitions
    pub fn update_layers(&mut self) {
        for map in &mut self.tilemaps {
            map.update_layers(&self.layer_definitions, &self.obj_templates);
        }
    }

    pub fn get_map_rects(&self, ignore: Option<ID>) -> Vec<Rectangle> {
        self.tilemaps
            .iter()
            .filter_map(|map| {
                if ignore.is_some_and(|id| map.id == id) {
                    return None;
                }

                Some(map.get_rect())
            })
            .collect()
    }

    pub fn add_map(&mut self, map: Tilemap) {
        self.tilemaps.push(map);
    }

    pub fn get_tiles(
        &mut self,
        map_id: ID,
        layer_id: ID,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        replace: Option<u32>
    ) -> Option<Vec<TileSelectionPoint>> {
        let map_maybe = self.get_map_mut(map_id);

        if let Some(map) = map_maybe {
            return map.get_tiles(layer_id, x, y, width, height, replace);
        }

        None
    }

    fn property_event(event: PropertyEvent) -> Message {
        Message::World(WorldEvent::Property(event))
    }
}

impl HasProperties for TilemapWorld {
    fn get_id(&self) -> ID {
        unimplemented!("This shouldn't be iterated over...");
    }

    fn get_properties(&self, _id: Option<ID>) -> Vec<PropertyGroup> {
        vec![
            PropertyGroup::new(
                "World",
                self.id.clone(),
                self.properties_open,
                false,
                false,
                vec![
                    PropertyData::new("Name", PropertyValue::String(self.name.clone()), true),
                    PropertyData::new("ID", PropertyValue::String(self.id.to_string().into_boxed_str()), false)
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
            _ => {
                let property_maybe = self.properties
                    .iter_mut()
                    .find(|property| property.id == value.id);

                if let Some(property) = property_maybe {
                    property.value = value.value.clone();
                    return true;
                }

                log_err!("Unknown world property '{}'", value.name);
            }
        }

        return false;
    }

    fn toggle_group_open(&mut self, group: Box<str>) {
        match group.as_ref() {
            "World" => {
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
