use std::rc::Rc;

use slint::{Model, ModelRc, ToSharedString, VecModel};

use crate::{MainWindow, TileLayer};

impl TileLayer {
	fn duplicate(&self) -> Self {

		let mut data: Vec<i32> = Vec::with_capacity(self.data.row_count());

		for item in self.data.clone().iter() {
			data.push(item);
		}

		Self {
			name: self.name.to_string().to_shared_string(),
			id: self.id,
			height: self.height,
			width: self.width,
			data: ModelRc::from(Rc::new(VecModel::from(data)))
		}
	}
}

pub struct MapState {
	layers: ModelRc<TileLayer>
}

impl MapState {
	pub fn save(window: &MainWindow) -> Self {
		let layers = window.get_layers();

		let mut layers_copy: Vec<TileLayer> = Vec::with_capacity(layers.row_count());

		for layer in layers.clone().iter() {
			layers_copy.push(layer.duplicate());
		}

		Self {
			layers: ModelRc::from(Rc::new(VecModel::from(layers_copy))),
		}
	}

	pub fn load(&self, window: &MainWindow) {
		window.set_layers(self.layers.clone());
	}
}