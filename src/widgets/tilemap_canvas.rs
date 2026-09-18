use iced::{Element, Length, Point, Rectangle, Renderer, Theme, Vector, advanced::image::Handle, mouse, widget::{canvas, image::FilterMethod}};

use crate::tilemap::tilemap::{Tilemap, TilemapLayer, TilemapWorld} ;

#[derive(Debug)]
pub struct TilemapCanvas<'a> {
	world: &'a TilemapWorld,
	offset: Vector,
}

impl<'a, Message> canvas::Program<Message> for TilemapCanvas<'a> {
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

		let center = frame.center() + self.offset;
		let center = Vector::new(center.x, center.y);

		for map in &self.world.tilemaps {
			frame.translate(Vector::new(map.x as f32, map.y as f32) + center);

			for layer in &map.layers {
				Self::draw_layer(layer, &mut frame, &bounds);
			}
		}

		vec![frame.into_geometry()]
	}
}

impl TilemapCanvas<'_> {
	pub fn view<'a, Message: 'a>(world: &'a TilemapWorld, offset: Vector) -> Element<'a, Message> {

		canvas(TilemapCanvas { world, offset }).width(Length::Fill).height(Length::Fill).into()
	}

	fn draw_layer(layer: &TilemapLayer,
					frame: &mut canvas::Frame,
					bounds: &Rectangle) {
		match layer {
			TilemapLayer::TileLayer(tile_layer) => {

				if let Some(image) = &tile_layer.image {

					let bytes = image.data().to_vec(); // I don't like having to clone it here...

					let layer = canvas::Image::new(Handle::from_rgba(image.width(), image.height(), bytes))
													.filter_method(FilterMethod::Nearest);

					frame.draw_image(*bounds, layer);
				}
			}
			_ => {}
		}
		
	}
}