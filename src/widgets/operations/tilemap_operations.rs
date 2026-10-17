use std::sync::{Arc, Mutex};

use iced::{advanced::widget::{Operation, operation::Outcome}, widget::Id};

use crate::{brush::tile_brush::TileBrush, widgets::tilemap_canvas::TilemapState};

pub fn set_brush(target: Id, brush: Arc<Mutex<dyn TileBrush>>) -> impl Operation<()> + Send {
	struct GetBrush {
		target: Id,
		brush: Arc<Mutex<dyn TileBrush>>
	}

	impl Operation<()> for GetBrush {
		fn custom(
			&mut self,
			id: Option<&Id>,
			_bounds: iced::Rectangle,
			state: &mut dyn std::any::Any,
		)
		{
			if let Some(id) = id && *id == self.target {
				if let Some(tilemap) = state.downcast_mut::<TilemapState>() {
                    unsafe {
                        // There will only ever be 1 reference to the brush
                        // so instead of holding an Arc<Mutex<_>>, it can be converted to a Box<_>
                        // it looks terrible, but it works
                        let brush_ptr = &mut *self.brush.lock().unwrap();

					    tilemap.brush = Some(Box::from_raw(brush_ptr));
                    }
				}
			}
		}

		fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<()>)) {
			operate(self);
		}

		fn finish(&self) -> Outcome<()> {
			Outcome::None
		}
	}

	GetBrush {
		target: target,
		brush: brush
	}
}