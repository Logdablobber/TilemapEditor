use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use raw_input::Event::KeyDown;
use raw_input::{Event, Key, Listen};

type KeybindMap = Arc<Mutex<HashMap<KeyEvent, Box<&'static (dyn Fn() -> () + Sync)>>>>;

#[derive(PartialEq, Eq, Hash)]
pub enum KeyEvent {
	Down(Key),
	Up(Key),
}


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
			Self::process_event(event, keybind_clone.clone());
		});

		Self {
			keys_down: Arc::new(Mutex::new(HashSet::new())),
			keybinds: keybinds
		}
	}

	pub fn process_event(event: Event, keybinds: KeybindMap) {
		let keybind = match event {
			Event::KeyDown { key, code: _ } => Some(KeyEvent::Down(key)),
			Event::KeyUp { key, code: _ } => Some(KeyEvent::Up(key)),
			_ => None
		};

		if keybind.is_none() {
			return;
		}

		let keybind = keybind.unwrap();

		let keybinds_lock = keybinds.lock().unwrap();

		if let Some(callback) = keybinds_lock.get(&keybind) {
			callback();
		}
	}

	pub fn add_keybind(&mut self, event: KeyEvent, callback: Box<&'static (dyn Fn() -> () + Sync)>) {
		let keybinds = Arc::get_mut(&mut self.keybinds).unwrap();

		keybinds.get_mut().unwrap().insert(event, callback);
	}

	
}