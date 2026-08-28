use crate::{ClippedImage, TileData};

impl TileData {
	pub fn from(data: Vec<ClippedImage>) -> Vec<TileData> {
		let mut res: Vec<TileData> = Vec::with_capacity(data.len());

		for i in 0..data.len() {
			res.push(TileData { image: data[i].to_owned(), tileId: i as i32 });
		}

		res
	}
}