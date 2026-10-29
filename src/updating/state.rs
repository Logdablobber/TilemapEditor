use iced::Task;

use crate::{ Editor, Message };

#[derive(Debug, Clone)]
pub enum StateEvent {
    Undo,
    Redo,
    SaveState,
}

impl Editor {
    pub fn update_state(&mut self, event: StateEvent) -> Task<Message> {
        match event {
            StateEvent::Undo => {
                return self.state_manager.revert_state(&mut self.world.borrow_mut());
            }
            StateEvent::Redo => {
                return self.state_manager.redo_state(&mut self.world.borrow_mut());
            }
            StateEvent::SaveState => {
                self.state_manager.save_state(&self.world.borrow());
            }
        }

        Task::none()
    }
}
