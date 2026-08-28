use std::cmp::min;

use fltk::{enums, image, prelude::{WidgetBase, WidgetExt}, widget};

pub struct Tilemap {
	inner: widget::Widget,
	width: i32,
	height: i32,
}

impl Tilemap {
	pub fn new(data: &[u8], width: i32, height: i32) -> Self {
		let image = image::PngImage::from_data(&data).unwrap();
		
		let mut inner = widget::Widget::default()
								.with_size(10, 10)
								.with_pos(0, 0);

		inner.set_frame(enums::FrameType::EngravedBox);
		inner.set_image(Some(image));

		inner.draw(move |i| { // we need a draw implementation
			let size = min(i.w(), i.h());

			for x in 1..width{
				for y in 1..height {
					let x_pos = i.x() + size * x;
					let y_pos = i.y() + size * y;

					i.image().unwrap().draw(x_pos, y_pos, size, size);
				}
			}
        });
		
		Self {
			inner,
			width,
			height
		}
	}

	pub fn on_resize(&self) {
		let size = min(self.inner.w(), self.inner.h());

		self.inner.image().unwrap().scale(size, size, true, true);
	}
}