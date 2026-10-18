use iced::Task;
use iced_anim::Event;

use crate::{Editor, Message};

#[derive(Debug, Clone)]
pub enum AnimationEvent {
	SidebarOffset(Event<f32>)
}

impl Editor {
	pub fn update_animation(&mut self, event: AnimationEvent) -> Task<Message> {
		match event {
			AnimationEvent::SidebarOffset(offset_event) => {
				self.sidebar_offset.update(offset_event);
			}
		}

		Task::none()
	}
}