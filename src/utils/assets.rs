use std::{ collections::HashMap, path::Path, sync::LazyLock };

use iced::{ advanced::svg, widget::image };
use regex::Regex;

use crate::{ ARCHIVE, utils::image_loader::ImageLoader };

static IMG_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r".*\.(png|jpg)$").unwrap());

#[derive(Debug, Clone, PartialEq)]
pub struct ImageAsset {
    pub handle: image::Handle,
    pub width: u32,
    pub height: u32,
}

pub struct Assets {
    pub images: HashMap<&'static str, ImageAsset>,
    pub svgs: HashMap<&'static str, svg::Handle>,
}

impl Assets {
    pub fn init() -> Self {
        let mut assets = Self { images: HashMap::new(), svgs: HashMap::new() };

        for name in ARCHIVE.names() {
            if IMG_REGEX.is_match(name) {
                let img_data = ImageLoader::load(name, true).unwrap();

                let img_width = img_data.width();
                let img_height = img_data.height();

                let handle = image::Handle::from_rgba(img_width, img_height, img_data.into_raw());

                assets.images.insert(
                    Path::new(name).file_stem().unwrap().to_str().unwrap(),
                    ImageAsset { handle, width: img_width, height: img_height }
                );
            } else if name.ends_with(".svg") {
                let svg_data = ARCHIVE.get(name).unwrap();

                let handle = svg::Handle::from_memory(svg_data);

                assets.svgs.insert(Path::new(name).file_stem().unwrap().to_str().unwrap(), handle);
            }
        }

        assets
    }
}
