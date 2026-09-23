use iced::{Point, keyboard::{self, Event::KeyReleased, key::Named}, mouse};

use crate::{Editor, Message, TilesetEvent, load, updating::tilemap::TilemapEvent};

#[derive(Debug, Clone)]
pub enum InputEvent {
	KeyEvent(keyboard::Event),
	ScrollEvent(mouse::ScrollDelta),
	MoveEvent(Point),
	MouseEvent(mouse::Event),
}

impl Editor {
	pub fn update_input(&mut self, event: InputEvent) {
	
		match event {
			InputEvent::KeyEvent(event) => {
				match event {
					KeyReleased { key, modified_key: _, physical_key: _, location: _, modifiers: _ } => {
						match key {
							keyboard::Key::Character(c) => {
								match c.as_str() {
									"c" => {
										if let Some(world) = load() {
											self.load_world(world);
										}
									},
									"l" => {
										self.update(Message::Tileset(TilesetEvent::ToggleSidebar));
									},
									"r" => {
										self.update(Message::Tilemap(TilemapEvent::SetRandom(!self.selection_state.random_enabled)));
									},
									"s" => {
										self.update(Message::Tilemap(TilemapEvent::SetSelectionMode(!self.selection_state.selection_enabled)));
									}
									_ => {}
								}
							}
							keyboard::Key::Named(key) => {
								match key {
									Named::Delete => {
										// delete selection
									},
									_ => {}
								}
							},
							_ => {}
						}
					},
					_ => {}
				}
			},
			_ => {}
		}
	}
}