use std::{arch::x86_64::_CMP_FALSE_OQ, collections::VecDeque, rc::Rc, sync::{Arc, Mutex, mpsc::{self, Receiver, SyncSender}}, thread};

use slint::{ ComponentHandle, Model, ModelRc, Weak };

use crate::{MainWindow, TileLayer, commands::command::Command, main};

#[derive(Clone)]
pub struct CommandProcessor {
	action_queue: Arc<Mutex<VecDeque<Box<dyn Command + Send>>>>,
	undo_stack: Arc<Mutex<VecDeque<Box<dyn Command + Send>>>>,
	redo_queue: Arc<Mutex<VecDeque<Box<dyn Command + Send>>>>,
	sender: SyncSender<bool>
}

unsafe impl Sync for CommandProcessor {}
unsafe impl Send for CommandProcessor {}

impl CommandProcessor {
	pub fn new(main_window: Rc<MainWindow>) -> Self {
		let (tx, rx) = mpsc::sync_channel::<bool>(100);

		let action_queue = Arc::new(Mutex::new(VecDeque::new()));
		let undo_stack = Arc::new(Mutex::new(VecDeque::new()));
		let redo_queue = Arc::new(Mutex::new(VecDeque::new()));

		let processor = Self {
			action_queue: action_queue.clone(),
			undo_stack: undo_stack.clone(),
			redo_queue: redo_queue.clone(),
			sender: tx,
		};

		let main_window_weak = main_window.as_weak();

		thread::spawn(move || {
			Self::process(&main_window_weak,
						action_queue,
						undo_stack,
						rx);
		});

		processor
	}

	pub fn process(main_window_weak: &Weak<MainWindow>,
					action_queue: Arc<Mutex<VecDeque<Box<dyn Command + Send>>>>,
					undo_stack: Arc<Mutex<VecDeque<Box<dyn Command + Send>>>>,
					reciever: Receiver<bool>) {

		'a: loop {
			let signal = reciever.recv().unwrap();

			if signal == false {
				break;
			}

			// drain the reciever
			while let Ok(signal) = reciever.try_recv() {
				if signal == false {
					break 'a;
				}
			}

			let mut action_queue_lock = action_queue.lock().unwrap();

			if action_queue_lock.is_empty() {
				return;
			}

			let mut undo_stack_lock = undo_stack.lock().unwrap();

			while !action_queue_lock.is_empty() {
				let action = action_queue_lock.pop_front().unwrap();

				action.execute(&main_window_weak.clone());

				undo_stack_lock.push_back(action);
			}
		}

		
	}

	pub fn run(&mut self, command: Box<dyn Command + Send>) {
		self.action_queue.lock().unwrap().push_back(command);

		self.redo_queue.lock().unwrap().clear();

		let _ = self.sender.try_send(true); // update the processor thread
	}

	pub fn undo(&mut self, main_window_weak: &Weak<MainWindow>) {
		let mut undo_stack = self.undo_stack.lock().unwrap();

		if undo_stack.is_empty() {
			return;
		}

		let action = undo_stack.pop_back().unwrap();

		action.undo(main_window_weak);

		self.redo_queue.lock().unwrap().push_front(action);
	}

	pub fn redo(&mut self, main_window_weak: &Weak<MainWindow>) {
		let mut redo_queue = self.redo_queue.lock().unwrap();

		if redo_queue.is_empty() {
			return;
		}

		let action = redo_queue.pop_front().unwrap();

		action.execute(main_window_weak);

		self.undo_stack.lock().unwrap().push_back(action);
	}

	// kills the process thread
	pub fn end(&mut self) {
		let _ = self.sender.send(false);
	}
}