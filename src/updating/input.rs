use std::sync::{Arc, Mutex};

use iced::{Point, Task, keyboard::{self, Event::KeyReleased, key::Named}, mouse};

use crate::{Editor, Message, TilesetEvent, brush::tile_brush::{DefaultBrush, FillBrush}, load, log, tilemap::tilemap_layer::TilemapLayer, updating::{state::StateEvent, tilemap::TilemapEvent, world::WorldEvent}};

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
											let msg = self.load_world(world.0);

											return world.1.chain(self.update(msg));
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
										let msg = self.new_world();

										return self.update(msg);
									},
									"m" => {
										return self.update(Message::World(WorldEvent::AddTilemapAt(0, 0)));
									},
									"q" => {
										log!("Set to fill brush");
										return self.update(Message::Tilemap(TilemapEvent::SetBrush(Arc::new(Mutex::new(FillBrush {})))));
									},
									"e" => {
										log!("Set to default brush");
										return self.update(Message::Tilemap(TilemapEvent::SetBrush(Arc::new(Mutex::new(DefaultBrush {})))));
									},
									_ => {}
								}
							}
							keyboard::Key::Named(key) => {
								match key {
									Named::Delete if self.current_dialog.is_none() => {
										if self.tile_selection.selection_enabled &&
											let Some(start_x) = self.tile_selection.selection_start_x &&
											let Some(start_y) = self.tile_selection.selection_start_y &&
											let Some(width) = self.tile_selection.selection_width &&
											let Some(height) = self.tile_selection.selection_height &&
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
												let map_width = map.cols;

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