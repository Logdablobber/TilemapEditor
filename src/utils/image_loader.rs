use std::rc::Rc;

use include_assets::NamedArchive;
use tiny_skia::Pixmap;

pub struct ImageLoader{}

impl ImageLoader {

	pub fn load(archive: Rc<NamedArchive>, path: &str) -> Option<Pixmap> {
		let data = archive.get(path);

		if data.is_none() {
			return None;
		}

		return Pixmap::decode_png(data.unwrap()).ok();
	}
}