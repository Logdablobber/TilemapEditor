
use std::default;

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use tiny_skia::{PixmapMut, PixmapPaint, PixmapRef, Transform};

use crate::{TileSet, primatives::point::Point, tilesets::tile_collection::TileCollection};

pub struct Renderer {
}

impl Renderer {

	// TODO: make it so that this can update with small changed 
	// this would allow animation support and make it more efficient
	pub fn batch_images(tile_collections: Vec<&TileCollection>, 
						width: u32, 
						height: u32,
						background: tiny_skia::Color,
						base_image: Option<Image>) -> Image {

		if width == 0 || height == 0 {
			return Image::default();
		}

		let mut pixel_buffer;

		let has_base_image = !base_image.is_none();

		if has_base_image {
			let base = base_image.unwrap();

			pixel_buffer = base.to_rgba8_premultiplied().unwrap();
		}
		else {
			pixel_buffer = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
		}

		let mut batched_pixmap = tiny_skia::PixmapMut::from_bytes(
			pixel_buffer.make_mut_bytes(),
			width, 
			height).unwrap();

		if !has_base_image {batched_pixmap.fill(background)}

		for collection in tile_collections {
			let buffer = collection.image.to_rgba8_premultiplied().unwrap();

			let buffer_width = buffer.width();

			let tile_width = collection.tile_width as u32;
			let tile_height = collection.tile_height as u32;

			// these are for cropping the tileset buffer
			let mut tile_bytes: Vec<u8> = Vec::with_capacity(tile_width as usize * tile_height as usize * 4);
			let src_bytes = buffer.as_bytes();
			let bw = buffer_width as usize;
			let tw = tile_width as usize;
			let th = tile_height as usize;

			for (tile_id, positions) in &collection.tiles {

				let x = (tile_id % collection.columns) * collection.tile_width;
				let y = (tile_id / collection.columns) * collection.tile_height;

				// Crop the tile bytes from the tileset buffer into a small pixmap
				let xi = x as usize;
				let yi = y as usize;
				tile_bytes.clear();
				for row in 0..th {
					let src_row = yi + row;
					let start = (src_row * bw + xi) * 4;
					let end = start + tw * 4;
					tile_bytes.extend_from_slice(&src_bytes[start..end]);
				}

				let tile_pixmap = PixmapRef::from_bytes(&tile_bytes, tile_width, tile_height).unwrap();

				Self::batch_image(&mut batched_pixmap, positions, tile_pixmap, tile_width as i32, tile_height as i32);
			}
		}

		//let _ = batched_pixmap.as_ref().save_png("C:\\ProgramData\\GithubRepos\\TilemapEditor\\src\\Assets\\pixmap.png");

		let image = Image::from_rgba8_premultiplied(pixel_buffer);

		return image;
	}

	fn batch_image(pixmap: &mut PixmapMut, 
					positions: &Vec<Point>, 
					tile_pixmap: PixmapRef,
					tile_width: i32,
					tile_height: i32) {
		const PAINT: PixmapPaint = PixmapPaint {
			blend_mode: tiny_skia::BlendMode::Source,
			opacity: 1.0,
			quality: tiny_skia::FilterQuality::Bilinear};

		for position in positions {
			pixmap.draw_pixmap(position.x * tile_width, position.y * tile_height, tile_pixmap, &PAINT, Transform::default(), None);
		}
	}
}