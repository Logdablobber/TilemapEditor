mod image_button;
mod tilemap;

use image_button::ImageButton;

use std::{rc::Rc, sync::Mutex};

use fltk::{app::{self, ClipboardContent::Image}, button::Button, enums, frame::Frame, prelude::*, window::Window};
use include_assets::{NamedArchive, include_dir};

use crate::tilemap::Tilemap;

#[derive(Debug, Clone, Copy)]
pub enum Message {
	Increment,
	Decrement,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let archive = NamedArchive::load(include_dir!("src/Assets"));
	let image_asset = archive.get("ejc.png").unwrap();

    let app = app::App::default().with_scheme(app::Scheme::Gleam);
	let mut wind = Window::default()
						.with_size(160, 200)
						.center_screen()
						.with_label("Counter");

	let tilemap = Tilemap::new(image_asset, 10, 10);

	wind.resize_callback( move |_,_,_,_,_| { tilemap.on_resize() });
	//let mut btn = ImageButton::new(image_asset);
	//btn.set_color(enums::Color::Cyan);
	//btn.set_callback(|_| println!("Clicked"));
	wind.make_resizable(true);
	wind.end();
	wind.show();

	app.run().unwrap();

	//println!("Our button was clicked {} times", btn.num_clicks());

	Ok(())
}
