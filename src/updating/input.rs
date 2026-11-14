use iced::{ Point, Task, keyboard::{ self, Event::KeyReleased, key::Named }, mouse };

use crate::{ Editor, Message, TilesetEvent, tilemap::layers::tile_layer::TileLayer, updating::{ state::StateEvent, world::WorldEvent } };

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
                    KeyReleased {
                        key,
                        modified_key: _,
                        physical_key: _,
                        location: _,
                        modifiers,
                    } => {
                        match key {
                            keyboard::Key::Character(c) => {
                                match c.as_str() {
                                    "p" if self.current_dialog.is_none() => {
                                        return self.update(
                                            Message::World(WorldEvent::LoadFromFile)
                                        );
                                    }
                                    "s" if self.current_dialog.is_none() && modifiers.control() => {
                                        return self.update(
                                            Message::World(
                                                WorldEvent::SaveToFile(!modifiers.shift())
                                            )
                                        );
                                    }
                                    "l" if self.current_dialog.is_none() => {
                                        return self.update(
                                            Message::Tileset(TilesetEvent::ToggleSidebar)
                                        );
                                    }
                                    "z" if modifiers.control() && self.current_dialog.is_none() => {
                                        return self.update(Message::State(StateEvent::Undo));
                                    }
                                    "y" if modifiers.control() && self.current_dialog.is_none() => {
                                        return self.update(Message::State(StateEvent::Redo));
                                    }
                                    "n" if self.current_dialog.is_none() => {
                                        let msg = self.new_world();

                                        return self.update(msg);
                                    }
                                    _ => {}
                                }
                            }
                            keyboard::Key::Named(key) => {
                                match key {
                                    Named::Delete if self.current_dialog.is_none() => {
                                        if
                                            self.tile_selection.selection_enabled &&
                                            let Some(start_x) =
                                                self.tile_selection.selection_start_x &&
                                            let Some(start_y) =
                                                self.tile_selection.selection_start_y &&
                                            let Some(width) = self.tile_selection.selection_width &&
                                            let Some(height) =
                                                self.tile_selection.selection_height &&
                                            let Some(map_id) = self.map_selection.selected_map &&
                                            let Some(layer_id) = self.map_selection.selected_layer
                                        {
                                            // clear the selection if it's being dragged
                                            let task = self.update(
                                                Message::Tileset(TilesetEvent::ResetTileSelection)
                                            );

                                            {
                                                let mut world = self.world.borrow_mut();

                                                let map = world.get_map_mut(map_id);

                                                if map.is_none() {
                                                    return Task::none();
                                                }

                                                let map = map.unwrap();

                                                let layer = map.get_layer_mut(layer_id);

                                                if
                                                    let Some(layer) = layer &&
                                                    let Some(layer) = layer._as_mut::<TileLayer>()
                                                {
                                                    for y in start_y..start_y + height {
                                                        for x in start_x..start_x + width {
                                                            layer.set_tile(x, y, 0);
                                                        }
                                                    }
                                                }
                                            }

                                            return task.chain(
                                                self.update(Message::State(StateEvent::SaveState))
                                            );
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }

        Task::none()
    }
}
