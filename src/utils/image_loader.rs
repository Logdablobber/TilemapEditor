use std::rc::Rc;

use include_assets::NamedArchive;
use tiny_skia::Pixmap;

use crate::ARCHIVE;

pub struct ImageLoader{}

impl ImageLoader {

	// local file is true when the file is in the archive, false when it is just a file on the filesystem
	pub fn load(path: &str, local_file: bool) -> Option<Pixmap> {
		if local_file {
			return Self::load_from_archive(path);
		} else {
			return Self::load_from_file(path);
		}
	}

	fn load_from_archive(path: &str) -> Option<Pixmap> {
		let data = ARCHIVE.get(path);

		if data.is_none() {
			return None;
		}

		return Pixmap::decode_png(data.unwrap()).ok();
	}

	fn load_from_file(path: &str) -> Option<Pixmap> {
		return Pixmap::load_png(path).ok();
	}
}