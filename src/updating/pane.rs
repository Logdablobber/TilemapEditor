use iced::{Task, widget::pane_grid::ResizeEvent};

use crate::{Editor, Message};

#[derive(Clone, Debug)]
pub enum PaneEvent {
	ResizeSidebar(ResizeEvent)
}

impl Editor {
	pub fn update_pane(&mut self, event: PaneEvent) -> Task<Message> {
		match event {
			PaneEvent::ResizeSidebar(resize) => {
				self.sidebar_state.resize(resize.split, resize.ratio);
			}
		}

		Task::none()
	}
}