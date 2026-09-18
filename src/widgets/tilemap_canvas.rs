use std::cell::RefCell;

use iced::{Element, Length, Point, Rectangle, Renderer, Size, Theme, Vector, advanced::image::Handle, mouse, widget::{Canvas, canvas, image::FilterMethod}};

use crate::tilemap::tilemap::{Tilemap, TilemapLayer, TilemapWorld} ;

#[derive(Debug, Default)]
pub struct TilemapCanvas {
	world: RefCell<TilemapWorld>,
	offset: Vector,
	scale: f32
}

impl<'a, Message> canvas::Program<Message> for TilemapCanvas {
	type State = ();

	fn draw(
		&self,
		_state: &(),
		renderer: &Renderer,
		_theme: &Theme,
		bounds: Rectangle,
		_cursor: mouse::Cursor
	) -> Vec<canvas::Geometry> {
		let mut frame = canvas::Frame::new(renderer, bounds.size());
		frame.scale(self.scale);

		for map in &self.world.borrow().tilemaps {
			frame.translate(Vector::new(map.x as f32, map.y as f32) + self.offset);

			for layer in &map.layers {
				Self::draw_layer(layer, &mut frame);
			}
		}

		vec![frame.into_geometry()]
	}
}

impl TilemapCanvas {
	pub fn view<'a, Message: 'a>(world: RefCell<TilemapWorld>, offset: Vector, scale: f32) -> Canvas<TilemapCanvas, Message> {

		canvas(TilemapCanvas { world, offset, scale }).width(Length::Fill).height(Length::Fill)
	}

	fn draw_layer(layer: &TilemapLayer,
					frame: &mut canvas::Frame,) {
		match layer {
			TilemapLayer::TileLayer(tile_layer) => {

				if let Some(image) = &tile_layer.image {

					let bytes = image.data().to_vec(); // I don't like having to clone it here...

					let layer = canvas::Image::new(Handle::from_rgba(image.width(), image.height(), bytes))
													.filter_method(FilterMethod::Nearest);

					frame.draw_image(Rectangle::new(Point::ORIGIN, Size::new(image.width() as f32, image.height() as f32)), layer);
				}
			}
			_ => {}
		}
		
	}
}