use std::{ cell::RefCell, rc::Rc };

use iced::{ Point, Rectangle, Size, advanced::graphics::geometry::Renderer as _, widget::canvas };
use serde::{ Deserialize, Serialize };

use crate::{
    log_err, tile_selection::{ TileSelection, TileSelectionPoint }, tilemap::{
        layer_definition::{ LayerDefinitionCollection, LayerType },
        object_definition::ObjectDefinitionCollection,
        tilemap_layer::Layer,
    }, tilesets::tileset_collection::TilesetCollection, utils::{ extensions::point::as_vector as _, id::ID }, widgets::tilemap_canvas::{ ResizeDrag, TilemapCanvas, TilemapState },
};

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

    pub fn init(&mut self, id: ID, layer_defs: Rc<RefCell<LayerDefinitionCollection>>) {
        self.id = id;
        self.layer_defs = layer_defs;
    }

    pub fn set_tile(&mut self, x: usize, y: usize, tile_id: u32) {
        if x >= self.cols || y >= self.rows {
            log_err!("Index out of range when setting tile at ({}, {})!", x, y);
			return;
        }

        self.data[y * self.cols + x] = tile_id;
    }

    pub fn get_tile(&self, x: usize, y: usize) -> u32 {
        if x >= self.cols || y >= self.rows {
            panic!("Index out of range when getting tile at ({}, {})!", x, y);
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

#[typetag::serde]
impl Layer for TileLayer {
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
        _obj_defs: &Rc<RefCell<ObjectDefinitionCollection>>
    ) {
        self.id = id;
        self.layer_defs = layer_defs.clone();
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        state: &TilemapState,
        tilesets: &TilesetCollection,
        selected_layer: bool,
        tile_selection: &TileSelection,
        editing_world: bool,
        viewport: &iced::Rectangle
    ) {
        let tile_size = Size::new(self.get_tile_width() as f32, self.get_tile_height() as f32);

        let mut frame = canvas::Frame::new(renderer, viewport.size());

        // draw low res tiles if zoomed out
        if editing_world {
            for y in 0..self.rows {
                for x in 0..self.cols {
                    let tile_rect = Rectangle::new(
                        Point::new((x as f32) * tile_size.width, (y as f32) * tile_size.height),
                        tile_size
                    );

                    if !viewport.intersects(&tile_rect) {
                        continue;
                    }

                    // draw low-res tiles
                    if editing_world {
                        let tile_id = self.get_tile(x, y);
                        if tile_id == 0 {
                            continue;
                        }

                        let color_result = tilesets.get_tile_average(tile_id);

                        if
                            let Ok(possible_color) = color_result &&
                            let Some(color) = possible_color
                        {
                            frame.fill_rectangle(tile_rect.position(), tile_rect.size(), color);
                        }
                    }
                }
            }

            renderer.draw_geometry(frame.into_geometry());
            return;
        }

        let tile_preview = if !selected_layer || tile_selection.selection_enabled {
            vec![]
        } else {
            if
                let Some(brush) = &state.brush &&
                let Some(mouse_x) = state.mouse_tile_x &&
                let Some(mouse_y) = state.mouse_tile_y &&
                mouse_x >= 0 &&
                mouse_y >= 0
            {
                brush.preview(
                    self,
                    Point::new(mouse_x as usize, mouse_y as usize),
                    state.left_down,
                    tile_selection
                )
            } else {
                vec![]
            }
        };

        for y in 0..self.rows {
            for x in 0..self.cols {
                let x_i32 = x as i32;
                let y_i32 = y as i32;

                let tile_rect = Rectangle::new(
                    Point::new((x as f32) * tile_size.width, (y as f32) * tile_size.height),
                    tile_size
                );

                if !viewport.intersects(&tile_rect) {
                    continue;
                }

                let mut tile_id = None;

                if selected_layer && state.over_map {
                    if tile_selection.selection_enabled {
                        if
                            let Some(start_x) = tile_selection.selection_start_x &&
                            x >= start_x &&
                            let Some(start_y) = tile_selection.selection_start_y &&
                            y >= start_y &&
                            let Some(width) = tile_selection.selection_width &&
                            x < start_x + width &&
                            let Some(height) = tile_selection.selection_height &&
                            y < start_y + height
                        {
                            let x1 = x - start_x;
                            let y1 = y - start_y;

                            for tile in &tile_selection.selected_tiles {
                                if x1 == tile.x && y1 == tile.y {
                                    tile_id = Some(tile.tile_id);
                                    break;
                                }
                            }
                        }
                    } else if
                        !state.right_down &&
                        let Some(mouse_x) = state.mouse_tile_x &&
                        let Some(mouse_y) = state.mouse_tile_y &&
                        x_i32 >= mouse_x &&
                        y_i32 >= mouse_y &&
                        TilemapCanvas::is_in_selection(x, y, tile_selection)
                    {
                        let x1 = x_i32 - mouse_x;
                        let y1 = y_i32 - mouse_y;

                        for tile in &tile_preview {
                            if x1 == (tile.x as i32) && y1 == (tile.y as i32) {
                                tile_id = Some(tile.tile_id);
                                break;
                            }
                        }
                    }
                }

                if tile_id == None {
                    tile_id = Some(self.get_tile(x, y));
                }

                tilesets.draw_tile(
                    &mut frame,
                    tile_id.unwrap(),
                    tile_rect.position().as_vector(),
                    viewport
                );
            }
        }

        renderer.draw_geometry(frame.into_geometry());
    }

    fn is_tile_layer(&self) -> bool {
        true
    }

    fn is_object_layer(&self) -> bool {
        false
    }
}
