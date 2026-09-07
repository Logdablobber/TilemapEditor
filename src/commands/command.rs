use std::collections::VecDeque;

use slint::FilterModel;
use slint::Model;
use slint::ModelRc;
use slint::Weak;

use crate::MainWindow;
use crate::SetTilesCommand;
use crate::TileDiff;
use crate::TileLayer;
use crate::SetTileCommand;


pub trait Command {
	fn execute(&self, main_window_weak: Weak<MainWindow>);

	fn undo(&self, main_window_weak: Weak<MainWindow>);
}

impl Command for SetTileCommand {
	fn execute(&self, main_window_weak: Weak<MainWindow>) {
		let layers = main_window_weak.unwrap().get_layers();

		for i in 0..layers.row_count() {
			if layers.row_data(i).unwrap().id != self.diff.layer_id {
				continue;
			}

			let diff = self.diff.clone();

			main_window_weak.upgrade_in_event_loop(move |mw| {
				let layer = mw.get_layers().row_data(i).unwrap();

				layer.data.set_row_data((layer.width * diff.y + diff.x) as usize, diff.to_id);
			}).unwrap();
			// run redraw method
		}
	}

	fn undo(&self, main_window_weak: Weak<MainWindow>) {
		let layers = main_window_weak.unwrap().get_layers();

		for i in 0..layers.row_count() {
			if layers.row_data(i).unwrap().id != self.diff.layer_id {
				continue;
			}

			let diff = self.diff.clone();

			main_window_weak.upgrade_in_event_loop(move |mw| {
				let layer = mw.get_layers().row_data(i).unwrap();

				layer.data.set_row_data((layer.width * diff.y + diff.x) as usize, diff.from_id);
			}).unwrap();
			// run redraw method
		}
	}
}

impl Command for SetTilesCommand {
	fn execute(&self, main_window_weak: Weak<MainWindow>) {
		let layers = main_window_weak.unwrap().get_layers();

		for i in 0..layers.row_count() {
			let layer = layers.row_data(i).unwrap();

			let diffs: Vec<TileDiff> = FilterModel::new(self.diffs.clone(), move |d| d.layer_id == layer.id).iter().collect();

			main_window_weak.upgrade_in_event_loop(move |mw| {
				let layer = mw.get_layers().row_data(i).unwrap();

				for diff in diffs {
					layer.data.set_row_data((layer.width * diff.y + diff.x) as usize, diff.to_id);
				}
			});
		}
	}
	
	fn undo(&self, main_window_weak: Weak<MainWindow>) {
		let layers = main_window_weak.unwrap().get_layers();

		for i in 0..layers.row_count() {
			let layer = layers.row_data(i).unwrap();

			let diffs: Vec<TileDiff> = FilterModel::new(self.diffs.clone(), move |d| d.layer_id == layer.id).iter().collect();

			main_window_weak.upgrade_in_event_loop(move |mw| {
				let layer = mw.get_layers().row_data(i).unwrap();

				for diff in diffs {
					layer.data.set_row_data((layer.width * diff.y + diff.x) as usize, diff.from_id);
				}
			});
		}
	}
}