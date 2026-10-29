use iced::Task;
use iced_anim::Event;

use crate::{ Editor, Message };

#[derive(Debug, Clone)]
pub enum AnimationEvent {
    SidebarOffset(Event<f32>),
    BrushSelectorRotation(Event<f32>),
}

impl Editor {
    pub fn update_animation(&mut self, event: AnimationEvent) -> Task<Message> {
        match event {
            AnimationEvent::SidebarOffset(offset_event) => {
                self.sidebar_offset.update(offset_event);
            }
            AnimationEvent::BrushSelectorRotation(rot_event) => {
                self.brush_icon_rotation.update(rot_event);
            }
        }

        Task::none()
    }
}
