use std::rc::Rc;

use include_assets::NamedArchive;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

pub struct ImageLoader{}

impl ImageLoader {

	pub fn load(archive: Rc<NamedArchive>, path: &str) -> Option<Image> {
		let data = archive.get(path);

		if data.is_none() {
			return None;
		}

		let image_buffer = image::load_from_memory(data.unwrap()).expect("Error loading tileset").into_rgba8();

		let pixel_buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
			image_buffer.as_raw(),
			image_buffer.width(),
			image_buffer.height(),
		);

		return Some(Image::from_rgba8(pixel_buffer));
	}
}