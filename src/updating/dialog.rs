use iced::{Task, task};

use crate::{Editor, Message, updating::dialog::DialogEvent::{CloseDialogs, OpenTilesetDialog}, widgets::dialog_panel::DialogState};

#[derive(Debug, Clone)]
pub enum DialogEvent {
	OpenTilesetDialog,
	CloseDialogs,
}

impl Editor {
	pub fn update_dialog(&mut self, event: DialogEvent) -> Task<Message> {
	
		match event {
			OpenTilesetDialog => {
				println!("Openning Dialog!");
				self.current_dialog = DialogState::TilesetDialog(self.world.clone());
			},
			CloseDialogs => {
				self.current_dialog = DialogState::None;
			}
		}

		Task::none()
	}
}