use iced::{Point, Task, keyboard::{self, Event::KeyReleased, key::Named}, mouse, widget::Id};

use crate::{Editor, Message, TilesetEvent, load, load_tileset, tilemap::{layer_definition::{LayerDefinition, LayerType}, tilemap_layer::TilemapLayer}, updating::{dialog::{DialogEvent, LayerDialogEvent, TilesetDialogEvent}, state::StateEvent}};

#[derive(Debug, Clone)]
pub enum InputEvent {
	KeyEvent(keyboard::Event),
	ScrollEvent(mouse::ScrollDelta),
	MoveEvent(Point),
	MouseEvent(mouse::Event),
}

impl Editor {
	pub fn update_input(&mut self, event: InputEvent) -> Task<Message> {
	
		match event {
			InputEvent::KeyEvent(event) => {
				match event {
					KeyReleased { key, modified_key: _, physical_key: _, location: _, modifiers } => {
						match key {
							keyboard::Key::Character(c) => {
								match c.as_str() {
									"p" if self.current_dialog.is_none() => {
										if	let Some(world) = load() {
											self.load_world(world.0);

											return world.1;
										}
									},
									"l" if self.current_dialog.is_none() => {
										return self.update(Message::Tileset(TilesetEvent::ToggleSidebar));
									},
									"z" if modifiers.control() && self.current_dialog.is_none() => {
										return self.update(Message::State(StateEvent::Undo));
									},
									"y" if modifiers.control() && self.current_dialog.is_none() => {
										return self.update(Message::State(StateEvent::Redo));
									},
									"n" if self.current_dialog.is_none() => {
										self.new_world();
									},
									_ => {}
								}
							}
							keyboard::Key::Named(key) => {
								match key {
									Named::Delete if self.current_dialog.is_none() => {
										if self.selection_state.selection_enabled &&
											let Some(start_x) = self.selection_state.selection_start_x &&
											let Some(start_y) = self.selection_state.selection_start_y &&
											let Some(width) = self.selection_state.selection_width &&
											let Some(height) = self.selection_state.selection_height &&
											let Some(map_id) = self.map_selection.selected_map &&
											let Some(layer_id) = self.map_selection.selected_layer {

											// clear the selection if it's being dragged
											let task = self.update(Message::Tileset(TilesetEvent::ResetTileSelection));

											{
												let mut world = self.world.borrow_mut();

												let map = world.get_map_mut(map_id);

												if map.is_none() {
													return Task::none();
												}

												let map = map.unwrap();
												let map_width = map.width;

												let layer = map.get_layer_mut(layer_id);

												if let Some(layer) = layer &&
													let TilemapLayer::TileLayer(layer) = layer {
													
													for y in start_y..(start_y + height) {
														for x in start_x..(start_x + width) {
														
															let index = y * map_width + x;

															layer.set_tile(index, 0);
														}
													}
												}
											}

											return task.chain(self.update(Message::State(StateEvent::SaveState)));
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
			},
			_ => {}
		}

		Task::none()
	}	
}