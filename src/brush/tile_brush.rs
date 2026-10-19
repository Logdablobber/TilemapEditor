use std::collections::HashSet;

use iced::{Point, Rectangle, Size, Vector, advanced::{image, svg}};

use crate::{ASSETS, log, tile_selection::{TileSelection, TileSelectionPoint}, tilemap::tilemap_layer::TileLayer, utils::extensions::rectangle::contains_pt};

pub enum BrushIcon {
    Image(image::Handle),
    Svg(svg::Handle),
}

pub trait TileBrush: Sync + Send + std::fmt::Debug {
    fn new(&self) -> Box<dyn TileBrush>;

    fn draw(&mut self,
            layer: &mut TileLayer,
            layer_size: Size<usize>,
            mouse_pos: Point<usize>,
            state: &TileSelection);

    fn preview(&self, 
                layer: &TileLayer,
                layer_size: Size<usize>,
                mouse_pos: Point<usize>,
                mouse_down: bool,
                state: &TileSelection) -> Vec<TileSelectionPoint>;

    fn get_icon(&self) -> BrushIcon;

    fn mouse_down(&mut self,
            _layer: &mut TileLayer,
            _layer_size: Size<usize>,
            _mouse_pos: Point<usize>,
            _state: &TileSelection) {}

    fn mouse_up(&mut self,
            _layer: &mut TileLayer,
            _layer_size: Size<usize>,
            _mouse_pos: Point<usize>,
            _state: &TileSelection) {}
    
    fn get_can_drag(&self) -> bool {false}
}

#[derive(Clone, Copy, Debug)]
pub struct DefaultBrush {}

impl TileBrush for DefaultBrush {
    fn new(&self) -> Box<dyn TileBrush> {
        Box::new(DefaultBrush {})
    }

    fn draw(&mut self,
            layer: &mut TileLayer,
            layer_size: Size<usize>,
            mouse_pos: Point<usize>,
            state: &TileSelection) {

        if state.selected_tiles.is_empty() { log!("No tiles selected!"); return; }

        let bounds_maybe = state.get_selection_rect();
        
        if state.random_enabled {
            if let Some(bounds) = bounds_maybe &&
                !bounds.contains_pt(mouse_pos) {
                return;
            }

            let tile = &state.selected_tiles[state.random_index];
            let index = mouse_pos.y * layer_size.width + mouse_pos.x;

            layer.set_tile(index, tile.tile_id);
            return;
        }

        for tile in &state.selected_tiles {
            let tile_pos = Point::new(mouse_pos.x + tile.x, mouse_pos.y + tile.y);

            if let Some(bounds) = bounds_maybe &&
                !bounds.contains_pt(tile_pos) {

                continue;
            }

            let index = tile_pos.y * layer_size.width + tile_pos.x;
            
            layer.set_tile(index, tile.tile_id);
        }
    }

    fn preview(&self, 
                _layer: &TileLayer,
                _layer_size: Size<usize>,
                mouse_pos: Point<usize>,
                _mouse_down: bool,
                state: &TileSelection) -> Vec<TileSelectionPoint> {

        if state.selected_tiles.is_empty() {return vec![]}

        let bounds_maybe = state.get_selection_rect();

        if state.random_enabled {
            if let Some(bounds) = bounds_maybe &&
                !bounds.contains_pt(mouse_pos) {

                return vec![];
            }

            let tile = &state.selected_tiles[state.random_index];

            return vec![TileSelectionPoint::new(0, 0, tile.tile_id)];
        }

        return state.selected_tiles.iter().filter(|selection| {
            if let Some(bounds) = bounds_maybe {
                let pt = mouse_pos + Vector::new(selection.x, selection.y);

                return bounds.contains_pt(pt);
            }

            return true;
        }).cloned().collect();
    }

    fn get_can_drag(&self) -> bool {true}

    fn get_icon(&self) -> BrushIcon {
        BrushIcon::Svg(ASSETS.svgs["paint"].clone())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FillBrush {}

impl FillBrush {

    fn get_tile_id(state: &TileSelection) -> u32 {
        if state.random_enabled {
            let random_index = rand::random_range(0..state.selected_tiles.len());

            return state.selected_tiles[random_index].tile_id;
        }

        return state.selected_tiles[0].tile_id;
    }

    fn bounds_contain_pt(tile: Option<Point<i32>>,
                        offset: Vector<i32>,
                        bounds_maybe: Option<Rectangle<i32>>) -> bool {

        if let Some(bounds) = bounds_maybe {
            let tile_pos = tile.unwrap() + offset;

            return bounds.contains_pt(tile_pos);
        }
        true
    }
}

impl TileBrush for FillBrush {
    fn new(&self) -> Box<dyn TileBrush> {
        Box::new(FillBrush {})
    }

    fn draw(&mut self,
            layer: &mut TileLayer,
            layer_size: Size<usize>,
            mouse_pos: Point<usize>,
            state: &TileSelection) {

        if state.selected_tiles.is_empty() {return;}

        let mouse_pos_i32 = Point::new(mouse_pos.x as i32, mouse_pos.y as i32);

        let bounds_maybe = state.get_selection_rect().map(|rect| Rectangle {x: rect.x as i32, y: rect.y as i32, width: rect.width as i32, height: rect.height as i32} );
        
        if let Some(bounds) = bounds_maybe &&
            !bounds.contains_pt(mouse_pos_i32) {

            return;
        }

        let start_id = layer.data[mouse_pos.y * layer_size.width + mouse_pos.x];

        let layer_width_i32 = layer_size.width as i32;
        let layer_size_i32 = layer_width_i32 * (layer_size.height as i32);

        let mut filled_tiles: HashSet<i32> = HashSet::with_capacity(1);

        let mouse_index = mouse_pos_i32.y * layer_width_i32 + mouse_pos_i32.x;
        layer.set_tile(mouse_index as usize, Self::get_tile_id(state));
        filled_tiles.insert(mouse_index);

        loop {
            let mut changed_tile = false;

            for tile in filled_tiles.clone() {
                let tile_point = if bounds_maybe.is_some() {Some(Point::new(tile % layer_width_i32, tile / layer_width_i32))} else {None};

                // top
                let above_index = tile - layer_width_i32;
                if above_index >= 0 && 
                    Self::bounds_contain_pt(tile_point, Vector::new(0, -1), bounds_maybe) &&
                    layer.data[above_index as usize] == start_id && 
                    filled_tiles.insert(above_index) {

                    layer.set_tile(above_index as usize, Self::get_tile_id(state));
                    changed_tile = true;
                }

                // bottom
                let below_index = tile + layer_width_i32;
                if below_index < layer_size_i32 && 
                    Self::bounds_contain_pt(tile_point, Vector::new(0, 1), bounds_maybe) &&
                    layer.data[below_index as usize] == start_id && 
                    filled_tiles.insert(below_index) {

                    layer.set_tile(below_index as usize, Self::get_tile_id(state));
                    changed_tile = true;
                }

                // left
                if tile % layer_width_i32 != 0 &&
                    Self::bounds_contain_pt(tile_point, Vector::new(1, 0), bounds_maybe) {

                    let left_index = tile - 1;
                    if layer.data[left_index as usize] == start_id && filled_tiles.insert(left_index) {

                        layer.set_tile(left_index as usize, Self::get_tile_id(state));
                        changed_tile = true;
                    }
                }

                // right
                if tile % layer_width_i32 != layer_width_i32 - 1 &&
                    Self::bounds_contain_pt(tile_point, Vector::new(1, 0), bounds_maybe) {

                    let right_index = tile + 1;
                    if layer.data[right_index as usize] == start_id && filled_tiles.insert(right_index) {

                        layer.set_tile(right_index as usize, Self::get_tile_id(state));
                        changed_tile = true;
                    }
                }
            }

            if !changed_tile {
                break;
            }
        }
    }

    fn preview(&self, 
                _layer: &TileLayer,
                _layer_size: Size<usize>,
                _mouse_pos: Point<usize>,
                _mouse_down: bool,
                _state: &TileSelection) -> Vec<TileSelectionPoint> {
        vec![]
    }

    fn get_icon(&self) -> BrushIcon {
        BrushIcon::Svg(ASSETS.svgs["paint"].clone())
    }
}