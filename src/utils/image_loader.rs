use std::io::Cursor;

use image::{ ImageBuffer, ImageReader, Rgba };

use crate::ARCHIVE;

pub type ImgBuffer = ImageBuffer<Rgba<u8>, Vec<u8>>;

pub struct ImageLoader {}

impl ImageLoader {
    // local file is true when the file is in the archive, false when it is just a file on the filesystem
    pub fn load(path: &str, local_file: bool) -> Option<ImgBuffer> {
        if local_file {
            return Self::load_from_archive(path);
        } else {
            return Self::load_from_file(path);
        }
    }

    fn load_from_archive(path: &str) -> Option<ImgBuffer> {
        let data = ARCHIVE.get(path);

        if data.is_none() {
            return None;
        }

        let image_res = ImageReader::new(Cursor::new(data.unwrap())).with_guessed_format();

        if let Ok(image_reader) = image_res {
            let image_decoded = image_reader.decode();

            if let Ok(image) = image_decoded {
                return Some(image.to_rgba8());
            }
        }

        None
    }

    fn load_from_file(path: &str) -> Option<ImgBuffer> {
        let image_res = ImageReader::open(path);

        if let Ok(image_reader) = image_res {
            let image_decoded = image_reader.decode();

            if let Ok(image) = image_decoded {
                return Some(image.to_rgba8());
            }
        }

        None
    }
}
