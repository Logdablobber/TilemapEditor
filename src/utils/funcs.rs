use std::rc::Rc;

use slint::ToSharedString;
use slint::{Model, ModelRc};

use crate::MainWindow;
use crate::SelectItem;

pub struct Funcs {}

impl Funcs {
	pub fn init(window: Rc<MainWindow>) {

		window.on_get_names(move |tilesets| {
			let mut names: Vec<SelectItem> = Vec::with_capacity(tilesets.row_count());

			for i in 0..tilesets.row_count() {
				let tileset = tilesets.row_data(i).expect("Failed to get tileset");
				names.push(SelectItem { label: tileset.text.clone(), value: "".to_shared_string() });
			}

			return ModelRc::from(Rc::new(slint::VecModel::from(names)));
		});
	}
}