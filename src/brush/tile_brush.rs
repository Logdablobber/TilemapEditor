use std::collections::HashSet;

use iced::{ Point, Rectangle, Vector, advanced::{ image, svg } };

use crate::{
    ASSETS,
    log,
    tile_selection::{ TileSelection, TileSelectionPoint },
    tilemap::layers::tile_layer::TileLayer,
    utils::{ assets::ImageAsset, extensions::rectangle::contains_pt },
};

#[derive(Debug, Clone, PartialEq)]
pub enum DynamicIcon {
    Image(ImageAsset),
    Svg(svg::Handle),
}

pub trait TileBrush: Sync + Send + std::fmt::Debug {
    fn new(&self) -> Box<dyn TileBrush>;

    fn draw(&mut self, layer: &mut TileLayer, mouse_pos: Point<usize>, state: &TileSelection);

    fn preview(
        &self,
        layer: &TileLayer,
        mouse_pos: Point<usize>,
        mouse_down: bool,
        state: &TileSelection
    ) -> Vec<TileSelectionPoint>;

    fn get_icon(&self) -> DynamicIcon;

    fn mouse_down(
        &mut self,
        _layer: &mut TileLayer,
        _mouse_pos: Point<usize>,
        _state: &TileSelection
    ) {}

    fn mouse_up(
        &mut self,
        _layer: &mut TileLayer,
        _mouse_pos: Point<usize>,
        _state: &TileSelection
    ) {}

    fn get_can_drag(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DefaultBrush {}

impl TileBrush for DefaultBrush {
    fn new(&self) -> Box<dyn TileBrush> {
        Box::new(DefaultBrush {})
    }

    fn draw(&mut self, layer: &mut TileLayer, mouse_pos: Point<usize>, state: &TileSelection) {
        if state.selected_tiles.is_empty() {
            log!("No tiles selected!");
            return;
        }

        let bounds_maybe = state.get_selection_rect();

        if state.random_enabled {
            if let Some(bounds) = bounds_maybe && !bounds.contains_pt(mouse_pos) {
                return;
            }

            let tile = &state.selected_tiles[state.random_index];

            layer.set_tile(mouse_pos.x, mouse_pos.y, tile.tile_id);
            return;
        }

        for tile in &state.selected_tiles {
            let tile_pos = Point::new(mouse_pos.x + tile.x, mouse_pos.y + tile.y);

            if let Some(bounds) = bounds_maybe && !bounds.contains_pt(tile_pos) {
                continue;
            }

            if tile_pos.x >= layer.cols || tile_pos.y >= layer.rows {
                continue;
            }

            layer.set_tile(tile_pos.x, tile_pos.y, tile.tile_id);
        }
    }

    fn preview(
        &self,
        _layer: &TileLayer,
        mouse_pos: Point<usize>,
        _mouse_down: bool,
        state: &TileSelection
    ) -> Vec<TileSelectionPoint> {
        if state.selected_tiles.is_empty() {
            return vec![];
        }

        let bounds_maybe = state.get_selection_rect();

        if state.random_enabled {
            if let Some(bounds) = bounds_maybe && !bounds.contains_pt(mouse_pos) {
                return vec![];
            }

            let tile = &state.selected_tiles[state.random_index];

            return vec![TileSelectionPoint::new(0, 0, tile.tile_id)];
        }

        return state.selected_tiles
            .iter()
            .filter(|selection| {
                if let Some(bounds) = bounds_maybe {
                    let pt = mouse_pos + Vector::new(selection.x, selection.y);

                    return bounds.contains_pt(pt);
                }

                return true;
            })
            .cloned()
            .collect();
    }

    fn get_can_drag(&self) -> bool {
        true
    }

    fn get_icon(&self) -> DynamicIcon {
        DynamicIcon::Svg(ASSETS.svgs["paint"].clone())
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

    fn try_add_pt(
        pt: (usize, usize),
        state: &TileSelection,
        bounds_maybe: Option<Rectangle<i32>>,
        layer: &mut TileLayer,
        start_id: u32,
        filled_tiles: &mut HashSet<(usize, usize)>
    ) -> bool {
        if
            let Some(bounds) = bounds_maybe &&
            !bounds.contains_pt(Point::new(pt.0 as i32, pt.1 as i32))
        {
            return false;
        }

        if layer.get_tile(pt.0, pt.1) == start_id && filled_tiles.insert(pt) {
            layer.set_tile(pt.0, pt.1, Self::get_tile_id(state));
            return true;
        }

        return false;
    }
}

impl TileBrush for FillBrush {
    fn new(&self) -> Box<dyn TileBrush> {
        Box::new(FillBrush {})
    }

    fn draw(&mut self, layer: &mut TileLayer, mouse_pos: Point<usize>, state: &TileSelection) {
        if state.selected_tiles.is_empty() {
            return;
        }

        let mouse_pos_i32 = Point::new(mouse_pos.x as i32, mouse_pos.y as i32);

        let bounds_maybe = state.get_selection_rect().map(|rect| Rectangle {
            x: rect.x as i32,
            y: rect.y as i32,
            width: rect.width as i32,
            height: rect.height as i32,
        });

        if let Some(bounds) = bounds_maybe && !bounds.contains_pt(mouse_pos_i32) {
            return;
        }

        let start_id = layer.get_tile(mouse_pos.x, mouse_pos.y);

        let mut filled_tiles: HashSet<(usize, usize)> = HashSet::with_capacity(1);

        layer.set_tile(mouse_pos.x, mouse_pos.y, Self::get_tile_id(state));
        filled_tiles.insert((mouse_pos.x, mouse_pos.y));

        loop {
            let mut changed_tile = false;

            for tile in filled_tiles.clone() {
                // make sure the point is inside the map,
                // inside the borders (if they exist),
                // is the same tile as the start one,
                // and that we haven't checked it before
                if tile.1 > 0 {
                    let above_point = (tile.0, tile.1 - 1);

                    if
                        Self::try_add_pt(
                            above_point,
                            state,
                            bounds_maybe,
                            layer,
                            start_id,
                            &mut filled_tiles
                        )
                    {
                        changed_tile = true;
                    }
                }

                if tile.1 < layer.rows {
                    let below_point = (tile.0, tile.1 + 1);

                    if
                        Self::try_add_pt(
                            below_point,
                            state,
                            bounds_maybe,
                            layer,
                            start_id,
                            &mut filled_tiles
                        )
                    {
                        changed_tile = true;
                    }
                }

                if tile.0 > 0 {
                    let left_point = (tile.0 - 1, tile.1);

                    if
                        Self::try_add_pt(
                            left_point,
                            state,
                            bounds_maybe,
                            layer,
                            start_id,
                            &mut filled_tiles
                        )
                    {
                        changed_tile = true;
                    }
                }

                // right
                if tile.0 < layer.cols {
                    let right_point = (tile.0 + 1, tile.1);

                    if
                        Self::try_add_pt(
                            right_point,
                            state,
                            bounds_maybe,
                            layer,
                            start_id,
                            &mut filled_tiles
                        )
                    {
                        changed_tile = true;
                    }
                }
            }

            if !changed_tile {
                break;
            }
        }
    }

    fn preview(
        &self,
        _layer: &TileLayer,
        _mouse_pos: Point<usize>,
        _mouse_down: bool,
        _state: &TileSelection
    ) -> Vec<TileSelectionPoint> {
        vec![]
    }

    fn get_icon(&self) -> DynamicIcon {
        DynamicIcon::Svg(ASSETS.svgs["fill"].clone())
    }
}
