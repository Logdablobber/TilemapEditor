use std::{fs::File, io::Read, path::PathBuf};

use iced::{Font, Settings, Task, font};

use crate::{Editor, Message, theme::Theme};

#[derive(Clone, Debug)]
pub enum SystemEvent {
	SetTheme(Theme),
	LoadFont(PathBuf),
}

impl Editor {
	pub fn update_system(&mut self, event: SystemEvent) -> Task<Message> {
		match event {
			SystemEvent::SetTheme(theme) => {
				self.theme = theme;
			}
			SystemEvent::LoadFont(path) => {
				if let Ok(mut file) = File::open(path) {
					let mut buf = Vec::new();

					let res = file.read_to_end(&mut buf);

					if res.is_err() {
						return Task::none();
					}

					return font::load(buf).map(|_| Message::None);
				}
			}
		}

		Task::none()
	}
}

