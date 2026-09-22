use std::collections::VecDeque;

use crate::states::map_state::MapState;

#[allow(dead_code)]
pub struct StateManager {
	states: VecDeque<MapState>,
	redo_cache: VecDeque<MapState>,
	max_capacity: usize,
}

impl StateManager {
	#[allow(dead_code)]
	pub fn new(max_capacity: usize) -> Self {
		Self {
			states: VecDeque::new(),
			redo_cache: VecDeque::new(),
			max_capacity: max_capacity
		}
	}

	/*pub fn save_state(&mut self, window: MainWindow) {
	
		let state = MapState::save(&window);

		self.states.push_back(state);

		if !self.redo_cache.is_empty() {
			self.redo_cache.clear();
		}

		self.check_capacity();

		self.update_undo(&window);

		println!("Saved State!");
	}

	pub fn revert_state(&mut self, window: MainWindow) {
		if self.states.len() < 2 {
			println!("No state to revert");
			return;
		}

		self.redo_cache.push_front(self.states.pop_back().unwrap());

		self.states.back().unwrap().load(&window);

		self.update_undo(&window);
		window.set_redo_enabled(true);

		println!("Reverted State!");
	}

	pub fn redo_state(&mut self, window: MainWindow) {
		if self.redo_cache.is_empty() {
			println!("No state to redo");
			return;
		}

		let state = self.redo_cache.pop_front().unwrap();

		state.load(&window);

		self.states.push_back(state);

		self.check_capacity();	

		self.update_redo(&window);
		window.set_undo_enabled(true);

		println!("State redo completed!");	
	}

	fn check_capacity(&mut self) {
		if self.max_capacity == 0 {
			return;
		}

		// if over max capacity, don't be
		while self.states.len() > self.max_capacity {
			self.states.pop_front();
		}
	}

	fn update_undo(&self, window: &MainWindow) {
		window.set_undo_enabled(self.states.len() > 1);
	}

	fn update_redo(&self, window: &MainWindow) {
		window.set_redo_enabled(self.redo_cache.len() > 0);
	}*/
}