use fltk::{prelude::*, *};
use std::cell::RefCell;
use std::rc::Rc;

pub struct ImageButton {
	inner: widget::Widget,
	num_clicks: Rc<RefCell<i32>>,
}

impl ImageButton {
    // our constructor
    pub fn new(data: &[u8]) -> Self {
		let image = image::PngImage::from_data(&data).unwrap();

        let mut inner = widget::Widget::default()
            .with_size(50, 50)
            .center_of_parent();

        inner.set_frame(enums::FrameType::EngravedBox);
		inner.set_image(Some(image));
        let num_clicks = 0;
        let num_clicks = Rc::from(RefCell::from(num_clicks));
        let clicks = num_clicks.clone();

        inner.draw(|i| { // we need a draw implementation
			i.image().unwrap().scale(i.w(), i.h(), true, true);
            i.image().unwrap().draw(i.x(), i.y(), i.w(), i.h());
        });

        inner.handle(move |i, ev| match ev {
            enums::Event::Push => {
                *clicks.borrow_mut() += 1; // increment num_clicks
                i.do_callback(); // do the callback which we'll set using set_callback().
                true
            }
            _ => false,
        });
        Self {
            inner,
            num_clicks,
        }
    }

    // get the times our button was clicked
    pub fn num_clicks(&self) -> i32 {
        *self.num_clicks.borrow()
    }
}

widget_extends!(ImageButton, widget::Widget, inner);