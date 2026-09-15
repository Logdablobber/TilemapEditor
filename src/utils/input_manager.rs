use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use raw_input::{Event, Key, Listen};

type KeybindMap = Arc<Mutex<HashMap<Event, Box<dyn Fn() -> ()>>>>;

pub struct InputManager {
	pub keys_down: Arc<Mutex<HashSet<Key>>>,
	pub keybinds: KeybindMap,
}

impl InputManager {
	pub fn new() -> Self {
		let keybinds = Arc::new(Mutex::new(HashMap::new()));

		let keybind_clone = keybinds.clone();

		Listen::start();
		Listen::subscribe(move |event| {
			Self::process_event(event, keybind_clone);
		});

		Self {
			keys_down: Arc::new(Mutex::new(HashSet::new())),
			keybinds: keybinds
		}
	}

	pub fn process_event(event: Event, keybinds: KeybindMap) {
		let keybinds_lock = keybinds.clone().lock().unwrap();

		if let Some(callback) = keybinds_lock.get(event) {
			callback.call();
		}
	}

	pub fn add_keybind(&mut self, event: Event, callback: Box<dyn Fn() -> ()>) {
		self.keybinds.get_mut().unwrap();
	}

	
}