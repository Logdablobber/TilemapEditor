use std::{collections::HashMap, path::Path, sync::LazyLock};

use iced::widget::image::Handle;
use regex::Regex;

use crate::{ARCHIVE, utils::image_loader::ImageLoader};

static IMG_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r".*\.(png|jpg)$").unwrap());

pub struct Assets {
    pub images: HashMap<&'static str, Handle>
}

impl Assets {
	pub fn init() -> Self {
		let mut assets = Self { images: HashMap::new() };

		for asset in ARCHIVE.names() {
			if IMG_REGEX.is_match(asset) {
				let img_data = ImageLoader::load(asset, true).unwrap();

				let handle = Handle::from_rgba(img_data.width(), img_data.height(), img_data.into_raw());

				assets.images.insert(Path::new(asset).file_stem().unwrap().to_str().unwrap(), handle);
			}
		}

		assets
	}
}