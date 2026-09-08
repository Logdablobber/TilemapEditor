use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc;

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
	fn execute(&self, main_window_weak: &Weak<MainWindow>);

	fn undo(&self, main_window_weak: &Weak<MainWindow>);
}

fn get_layer_ids(main_window_weak: Weak<MainWindow>) -> Arc<Mutex<Vec<i32>>> {
	let layer_ids: Arc<Mutex<Vec<i32>>> = Arc::new(Mutex::new(vec![]));
	let (tx, rx) = mpsc::sync_channel(1);

	let layer_ids_clone = layer_ids.clone();
	let _ = main_window_weak.upgrade_in_event_loop(move |mw| {
		layer_ids_clone.lock().unwrap().extend(mw.get_layers().iter().map(|x| x.id));
		let  _= tx.try_send(true);
	});

	let _ = rx.recv();

	return layer_ids;
}

unsafe impl Send for SetTileCommand {}
impl Command for SetTileCommand {
	fn execute(&self, main_window_weak: &Weak<MainWindow>) {
		let layer_ids = get_layer_ids(main_window_weak.clone());
		let layer_ids = layer_ids.lock().unwrap();

		for i in 0..layer_ids.len() {
			if layer_ids[i] != self.diff.layer_id {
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

	fn undo(&self, main_window_weak: &Weak<MainWindow>) {
		let layer_ids = get_layer_ids(main_window_weak.clone());
		let layer_ids = layer_ids.lock().unwrap();

		for i in 0..layer_ids.len() {
			if layer_ids[i] != self.diff.layer_id {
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

unsafe impl Send for SetTilesCommand {}
impl Command for SetTilesCommand {
	fn execute(&self, main_window_weak: &Weak<MainWindow>) {
		let layer_ids = get_layer_ids(main_window_weak.clone());
		let layer_ids = layer_ids.lock().unwrap();

		for i in 0..layer_ids.len() {
			let layer_id = layer_ids[i];

			let diffs: Vec<TileDiff> = FilterModel::new(self.diffs.clone(), move |d| d.layer_id == layer_id).iter().collect();

			let _ = main_window_weak.upgrade_in_event_loop(move |mw| {
				let layer = mw.get_layers().row_data(i).unwrap();

				for diff in diffs {
					layer.data.set_row_data((layer.width * diff.y + diff.x) as usize, diff.to_id);
				}
			});
		}
	}
	
	fn undo(&self, main_window_weak: &Weak<MainWindow>) {
		let layer_ids = get_layer_ids(main_window_weak.clone());
		let layer_ids = layer_ids.lock().unwrap();

		for i in 0..layer_ids.len() {
			let layer_id = layer_ids[i];

			let diffs: Vec<TileDiff> = FilterModel::new(self.diffs.clone(), move |d| d.layer_id == layer_id).iter().collect();

			let _ = main_window_weak.upgrade_in_event_loop(move |mw| {
				let layer = mw.get_layers().row_data(i).unwrap();

				for diff in diffs {
					layer.data.set_row_data((layer.width * diff.y + diff.x) as usize, diff.from_id);
				}
			});
		}
	}
}