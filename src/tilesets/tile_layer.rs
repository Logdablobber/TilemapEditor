use slint::Model;

use crate::TileLayer;

impl TileLayer {
	pub fn get_tile(&self, x: i32, y: i32) -> i32 {
		if x < 0 || x >= self.width || y < 0 || y >= self.height {
			return -1;
		}

		let index = y * self.width + x;

		return self.data.row_data(index as usize).unwrap();
	}
}