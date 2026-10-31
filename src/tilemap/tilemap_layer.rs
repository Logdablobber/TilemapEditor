use std::{ cell::RefCell, rc::Rc };

use iced::Size;
use serde::{ Deserialize, Serialize };

use crate::{
    tile_selection::TileSelectionPoint, tilemap::layer_definition::{ LayerDefinitionCollection, LayerType }, utils::id::ID, widgets::{property_editor::property::{HasProperties, Property, PropertyGroup}, tilemap_canvas::ResizeDrag},
};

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
    pub fn init(&mut self, layer_defs: Rc<RefCell<LayerDefinitionCollection>>) {
        self.layer_defs = layer_defs.clone();

        match &mut self.layer_data {
            LayerData::None => {}
            LayerData::TileLayer(tile_layer) => {
                tile_layer.layer_defs = layer_defs;
                tile_layer.id = self.id;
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
        todo!();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(tag = "type")]
pub enum LayerData {
    #[default]
    None,
    #[serde(alias = "tileLayer")] TileLayer(TileLayer),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct TileLayer {
    #[serde(skip)]
    layer_defs: Rc<RefCell<LayerDefinitionCollection>>,
    #[serde(skip)]
    id: ID,

    pub cols: usize,
    pub rows: usize,

    pub data: Vec<u32>,
}

impl TileLayer {
    pub fn new(cols: usize, rows: usize) -> Self {
        Self {
            cols: cols,
            rows: rows,
            data: vec![0; cols * rows],
            ..Default::default()
        }
    }

    pub fn set_tile(&mut self, x: usize, y: usize, tile_id: u32) {
        if x >= self.cols || y >= self.rows {
            panic!("Index out of range!");
        }

        self.data[y * self.cols + x] = tile_id;
    }

    pub fn get_tile(&self, x: usize, y: usize) -> u32 {
        if x >= self.cols || y >= self.rows {
            panic!("Index out of range!");
        }

        self.data[y * self.cols + x]
    }

    pub fn update_tile_ids(&mut self, old_first_guids: &Vec<u32>, new_first_guids: &Vec<u32>) {
        let tileset_len = old_first_guids.len();

        for i in 0..self.data.len() {
            let guid = self.data[i];

            for j in 0..tileset_len {
                let first_guid = old_first_guids[j];

                if guid < first_guid {
                    continue;
                }

                if j == tileset_len - 1 || guid < old_first_guids[j + 1] {
                    self.data[i] = guid - old_first_guids[j] + new_first_guids[j];
                    break;
                }
            }
        }
    }

    pub fn update_size(&mut self, anchor: ResizeDrag, new_size: Size) {
        let new_size_tiles = Size::new(
            (new_size.width / (self.get_tile_width() as f32)).ceil() as usize,
            (new_size.height / (self.get_tile_height() as f32)).ceil() as usize
        );

        match anchor {
            ResizeDrag::None | ResizeDrag::Center => {}

            ResizeDrag::Top => {
                assert!(
                    self.cols == new_size_tiles.width,
                    "Width must be the same when vertically resizing"
                );

                self.resize_top(new_size_tiles);
            }

            ResizeDrag::TopLeft => {
                self.resize_left(new_size_tiles);

                self.resize_top(new_size_tiles);
            }

            ResizeDrag::TopRight => {
                self.resize_right(new_size_tiles);

                self.resize_top(new_size_tiles);
            }

            ResizeDrag::Bottom => {
                assert!(
                    self.cols == new_size_tiles.width,
                    "Width must be the same when vertically resizing"
                );

                self.resize_bottom(new_size_tiles);
            }

            ResizeDrag::BottomLeft => {
                self.resize_left(new_size_tiles);

                self.resize_bottom(new_size_tiles);
            }

            ResizeDrag::BottomRight => {
                self.resize_right(new_size_tiles);

                self.resize_bottom(new_size_tiles);
            }

            ResizeDrag::Left => {
                assert!(
                    self.rows == new_size_tiles.height,
                    "Height must be the same when horizontally resizing"
                );

                self.resize_left(new_size_tiles);
            }

            ResizeDrag::Right => {
                assert!(
                    self.rows == new_size_tiles.height,
                    "Height must be the same when horizontally resizing"
                );

                self.resize_right(new_size_tiles);
            }
        }
    }

    fn resize_top(&mut self, new_size: Size<usize>) {
        let height_dif = (new_size.height as i32) - (self.rows as i32);

        if height_dif == 0 {
            return;
        }

        if height_dif < 0 {
            self.data.drain(0..(height_dif.abs() as usize) * new_size.width);

            self.rows = new_size.height;
            return;
        }

        self.data.splice(..0, vec![0; height_dif as usize * new_size.width]);
        self.rows = new_size.height;
    }

    fn resize_bottom(&mut self, new_size: Size<usize>) {
        let height_dif = (new_size.height as i32) - (self.rows as i32);

        if height_dif == 0 {
            return;
        }

        if height_dif < 0 {
            self.data.drain(new_size.height * new_size.width..self.rows * new_size.width);

            self.rows = new_size.height;
            return;
        }

        self.data.append(&mut vec![0; height_dif as usize * new_size.width]);
        self.rows = new_size.height;
    }

    fn resize_left(&mut self, new_size: Size<usize>) {
        let width_dif = (new_size.width as i32) - (self.cols as i32);

        if width_dif == 0 {
            return;
        }

        if width_dif < 0 {
            for y in (0..self.rows).rev() {
                let y1 = y * self.cols;

                self.data.drain(y1..y1 + (width_dif.abs() as usize));
            }

            self.cols = new_size.width;
            return;
        }

        for y in (0..self.rows).rev() {
            let y1 = y * self.cols;

            self.data.splice(y1..y1, vec![0; width_dif as usize]);
        }
        self.cols = new_size.width;
    }

    fn resize_right(&mut self, new_size: Size<usize>) {
        let width_dif = (new_size.width as i32) - (self.cols as i32);

        if width_dif == 0 {
            return;
        }

        if width_dif < 0 {
            for y in (0..self.rows).rev() {
                let y1 = (y + 1) * self.cols;

                self.data.drain(y1 - (width_dif.abs() as usize)..y1);
            }
            self.cols = new_size.width;
            return;
        }

        for y in (0..self.rows).rev() {
            let y1 = (y + 1) * self.cols;

            self.data.splice(y1..y1, vec![0; width_dif as usize]);
        }
        self.cols = new_size.width;
    }

    pub fn get_tiles(
        &mut self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        replace: Option<u32>
    ) -> Vec<TileSelectionPoint> {
        let mut selection = Vec::with_capacity(width * height);

        for y1 in y..y + height {
            for x1 in x..x + width {
                if x1 >= self.cols || y1 >= self.rows {
                    selection.push(TileSelectionPoint::new(x1 - x, y1 - y, 0));
                    continue;
                }

                selection.push(TileSelectionPoint::new(x1 - x, y1 - y, self.get_tile(x1, y1)));

                if let Some(replace_index) = replace {
                    self.set_tile(x1, y1, replace_index);
                }
            }
        }

        selection
    }

    pub fn get_tile_width(&self) -> usize {
        let layers = self.layer_defs.borrow();
        let layer = layers.get_layer_by_id(self.id).unwrap();

        if let LayerType::TileLayer(tile_layer) = layer.layer_type {
            return tile_layer.tile_width;
        }

        panic!("Not a tile layer!");
    }

    pub fn get_tile_height(&self) -> usize {
        let layers = self.layer_defs.borrow();
        let layer = layers.get_layer_by_id(self.id).unwrap();

        if let LayerType::TileLayer(tile_layer) = layer.layer_type {
            return tile_layer.tile_height;
        }

        panic!("Not a tile layer!");
    }
}