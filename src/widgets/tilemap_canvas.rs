use iced::{Element, Rectangle, Renderer, Theme, advanced::image::Handle, mouse, widget::canvas};

use crate::{tilemap::tilemap::{Tilemap, TilemapLayer}};

#[derive(Debug)]
pub struct TilemapCanvas<'a> {
	tilemap: &'a Tilemap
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

		for layer in &self.tilemap.layers {
			match layer {
				TilemapLayer::TileLayer(tile_layer) => {
					if let Some(image) = &tile_layer.image {
						let bytes = image.data().to_vec(); // I don't like having to clone it here...

						let layer = canvas::Image::new(Handle::from_rgba(image.width(), image.height(), bytes));

						frame.draw_image(bounds, layer);
					}	
				}
				_ => {}
			}
		}		

		vec![frame.into_geometry()]
	}
}

impl TilemapCanvas<'_> {
	pub fn view<'a, Message: 'a>(tilemap: &'a Tilemap) -> Element<'a, Message> {
		canvas(TilemapCanvas { tilemap }).into()
	}
}