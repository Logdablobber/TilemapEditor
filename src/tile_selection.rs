use iced::Rectangle;

use crate::utils::funcs;

#[derive(Default, Clone)]
pub struct TileSelection {
    pub selected_tiles: Vec<TileSelectionPoint>,
    pub random_enabled: bool,
    pub random_index: usize,

    // this is for drag selecting
    pub selection_enabled: bool,
    pub selection_start_x: Option<usize>,
    pub selection_start_y: Option<usize>,
    pub selection_width: Option<usize>,
    pub selection_height: Option<usize>,
}

impl std::fmt::Debug for TileSelection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TileSelection")
            .field("selected_tiles", &self.selected_tiles)
            .field("random_enabled", &self.random_enabled)
            .field("random_index", &self.random_index)
            .field("selection_enabled", &self.selection_enabled)
            .field("selection_start_x", &self.selection_start_x)
            .field("selection_start_y", &self.selection_start_y)
            .field("selection_width", &self.selection_width)
            .field("selection_height", &self.selection_height)
            .finish()
    }
}

impl TileSelection {
    pub fn get_selection_rect(&self) -> Option<Rectangle<usize>> {
        if
            let Some(x) = self.selection_start_x &&
            let Some(y) = self.selection_start_y &&
            let Some(width) = self.selection_width &&
            let Some(height) = self.selection_height
        {
            return Some(Rectangle { x: x, y: y, width: width, height: height });
        }

        None
    }

    pub fn trim_top(&mut self, amount: usize) {
        self.selection_width = self.selection_width.map(|width| width - amount);

        self.selected_tiles = self.selected_tiles
            .iter()
            .filter_map(|item| {
                if item.y < amount {
                    return None;
                }

                return Some(TileSelectionPoint::new(item.x, item.y - amount, item.tile_id));
            })
            .collect();
    }

    pub fn trim_bottom(&mut self, amount: usize) {
        let max_y = self.selection_height.unwrap() - amount;

        self.selected_tiles = self.selected_tiles
            .iter()
            .filter(|item| {
                if item.y >= max_y {
                    return false;
                }

                return true;
            })
            .cloned()
            .collect();
    }

    pub fn trim_left(&mut self, amount: usize) {
        self.selection_height = self.selection_height.map(|height| height - amount);

        self.selected_tiles = self.selected_tiles
            .iter()
            .filter_map(|item| {
                if item.x < amount {
                    return None;
                }

                return Some(TileSelectionPoint::new(item.x - amount, item.y, item.tile_id));
            })
            .collect();
    }

    pub fn trim_right(&mut self, amount: usize) {
        let max_x = self.selection_width.unwrap() - amount;

        self.selected_tiles = self.selected_tiles
            .iter()
            .filter(|item| {
                if item.x >= max_x {
                    return false;
                }

                return true;
            })
            .cloned()
            .collect();
    }
}

#[derive(Default, Debug, Clone)]
pub struct TileSelectionPoint {
    pub x: usize,
    pub y: usize,
    pub tile_id: u32,
}

const POS_BYTES: usize = size_of::<usize>();
const ID_BYTES: usize = size_of::<u32>();

const DATA_BYTES: usize = POS_BYTES * 2 + ID_BYTES;

impl TileSelectionPoint {
    pub fn new(x: usize, y: usize, tile_id: u32) -> Self {
        Self {
            x: x,
            y: y,
            tile_id: tile_id,
        }
    }

    pub fn serialize(&self) -> [u8; DATA_BYTES] {
        let mut res = [0; DATA_BYTES];

        res[..POS_BYTES].copy_from_slice(&funcs::encode(self.x));
        res[POS_BYTES..POS_BYTES * 2].copy_from_slice(&funcs::encode(self.y));
        res[POS_BYTES * 2..].copy_from_slice(&funcs::encode(self.tile_id));

        res
    }

    pub fn deserialize(data: &[u8]) -> Self {
        let mut new_pt = Self::new(0, 0, 0);

        new_pt.x = funcs::decode(&data[..POS_BYTES]).unwrap();
        new_pt.y = funcs::decode(&data[POS_BYTES..POS_BYTES * 2]).unwrap();
        new_pt.tile_id = funcs::decode(&data[POS_BYTES * 2..]).unwrap();

        new_pt
    }
}
