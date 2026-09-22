use crate::tilemap::tilemap::Tilemap;

#[allow(dead_code)]
pub struct MapState {
	layers: Tilemap
}

/*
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
}*/