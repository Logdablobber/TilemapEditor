use std::{ cell::RefCell, cmp::max, rc::Rc };

use iced::{ Task, advanced::widget::operate, widget::Id };

use crate::{
    Editor,
    Message,
    brush::tile_brush::TileBrush,
    log,
    log_err,
    utils::id::ID,
    widgets::{
        operations::tilemap_operations,
        property_editor::property::{ HasProperties, PropertyEvent },
        tilemap_canvas::TilemapCanvas,
    },
};

#[derive(Debug, Clone)]
pub enum TilemapEvent {
    SetTile(usize, usize),
    EraseTile(usize, usize),

    ClearTiles(usize, usize, usize, usize),

    SetActiveLayer(ID),
    SetActiveLayerIndex(usize),
    SetLayerEnabled(ID, bool),

    ResetDragSelection,
    SetDragSelection(usize, usize, usize, usize),
    PickupSelection,
    MoveSelection(i32, i32),

    SetBrushIndex(usize),
    SetBrush(Rc<RefCell<Box<dyn TileBrush>>>),

    Property(PropertyEvent),
}

unsafe impl Send for TilemapEvent {}

impl Editor {
    pub fn update_tilemap(&mut self, event: TilemapEvent) -> Task<Message> {
        match event {
            TilemapEvent::SetTile(x, y) => {
                if
                    let Some(selected_map) = self.map_selection.selected_map &&
                    let Some(selected_layer) = self.map_selection.selected_layer
                {
                    if self.tile_selection.random_enabled && !self.tile_selection.selection_enabled {
                        if self.tile_selection.selected_tiles.len() == 0 {
                            return Task::none();
                        }

                        if !TilemapCanvas::is_in_selection(x, y, &self.tile_selection) {
                            return Task::none();
                        }

                        let selection = self.tile_selection.selected_tiles
                            [self.tile_selection.random_index].tile_id;

                        self.world
                            .borrow_mut()
                            .set_tile(selected_map, selected_layer, x, y, selection);
                        return Task::none();
                    }
                    self.world
                        .borrow_mut()
                        .set_tiles(selected_map, selected_layer, x, y, &self.tile_selection);
                }
            }
            TilemapEvent::EraseTile(x, y) => {
                if !TilemapCanvas::is_in_selection(x, y, &self.tile_selection) {
                    return Task::none();
                }

                if
                    let Some(selected_map) = self.map_selection.selected_map &&
                    let Some(selected_layer) = self.map_selection.selected_layer
                {
                    self.world.borrow_mut().set_tile(selected_map, selected_layer, x, y, 0);
                }
            }

            TilemapEvent::ClearTiles(x, y, width, height) => {
                if
                    let Some(selected_map_id) = self.map_selection.selected_map &&
                    let Some(selected_layer_id) = self.map_selection.selected_layer
                {
                    self.world
                        .borrow_mut()
                        .clear_tiles(selected_map_id, selected_layer_id, x, y, width, height);
                }
            }

            TilemapEvent::SetActiveLayer(id) => {
                if self.map_selection.selected_map.is_none() {
                    return Task::none();
                }

                let world = self.world.borrow();

                let map = world.get_map(self.map_selection.selected_map.unwrap());

                if map.is_none() {
                    return Task::none();
                }

                if map.unwrap().contains(id) {
                    self.map_selection.selected_layer = Some(id);

                    drop(world);

                    return self.update(Message::Tilemap(TilemapEvent::ResetDragSelection));
                }
            }
            TilemapEvent::SetActiveLayerIndex(index) => {
                let world = self.world.borrow();
                let layers = world.layer_definitions.borrow();

                let layer = layers.get_layer(index);

                self.map_selection.selected_layer = Some(layer.id);

                drop(layers);
                drop(world);

                return self.update(Message::Tilemap(TilemapEvent::ResetDragSelection));
            }
            TilemapEvent::SetLayerEnabled(id, enabled) => {
                if self.map_selection.selected_map.is_none() {
                    return Task::none();
                }

                let mut world = self.world.borrow_mut();

                let map = world.get_map_mut(self.map_selection.selected_map.unwrap());

                if map.is_none() {
                    return Task::none();
                }

                let layer = map.unwrap().get_layer_mut(id);

                if layer.is_none() {
                    return Task::none();
                }

                let layer = layer.unwrap();

                layer.enabled = enabled;
            }

            TilemapEvent::ResetDragSelection => {
                self.tile_selection.selection_start_x = None;
                self.tile_selection.selection_start_y = None;
                self.tile_selection.selection_width = None;
                self.tile_selection.selection_height = None;

                self.tile_selection.selected_tiles = vec![];
            }
            TilemapEvent::SetDragSelection(x, y, width, height) => {
                self.tile_selection.selection_start_x = Some(x);
                self.tile_selection.selection_start_y = Some(y);
                self.tile_selection.selection_width = Some(width);
                self.tile_selection.selection_height = Some(height);
            }
            TilemapEvent::PickupSelection => {
                if
                    self.map_selection.selected_map.is_none() ||
                    self.map_selection.selected_layer.is_none()
                {
                    return Task::none();
                }

                let mut world = self.world.borrow_mut();

                if
                    let Some(selected_map_id) = self.map_selection.selected_map &&
                    let Some(selected_layer_id) = self.map_selection.selected_layer &&
                    let Some(start_x) = self.tile_selection.selection_start_x &&
                    let Some(start_y) = self.tile_selection.selection_start_y &&
                    let Some(width) = self.tile_selection.selection_width &&
                    let Some(height) = self.tile_selection.selection_height
                {
                    let new_selection = world.get_tiles(
                        selected_map_id,
                        selected_layer_id,
                        start_x,
                        start_y,
                        width,
                        height,
                        Some(0)
                    );

                    if let Some(selection) = new_selection {
                        self.tile_selection.selected_tiles = selection;
                    }
                }
            }
            TilemapEvent::MoveSelection(dx, dy) => {
                if
                    let Some(old_x) = self.tile_selection.selection_start_x &&
                    let Some(old_y) = self.tile_selection.selection_start_y
                {
                    let x = max((old_x as i32) + dx, 0);
                    let y = max((old_y as i32) + dy, 0);

                    self.tile_selection.selection_start_x = Some(x as usize);
                    self.tile_selection.selection_start_y = Some(y as usize);
                }
            }
            TilemapEvent::SetBrushIndex(index) => {
                self.selected_brush = index;

                log!("Set brush index to {index}");

                return self.update(
                    Message::Tilemap(
                        TilemapEvent::SetBrush(Rc::new(RefCell::new(self.brushes[index].new())))
                    )
                );
            }
            TilemapEvent::SetBrush(brush) => {
                let brush = brush.borrow().new();

                return operate(tilemap_operations::set_brush(Id::new("tilemap canvas"), brush)).map(
                    |_| Message::None
                );
            }

            TilemapEvent::Property(property_event) => {
                match property_event {
                    PropertyEvent::UpdateProperty(id, property) => {
                        let mut world = self.world.borrow_mut();

                        if let Some(map) = world.get_map_mut(id) {
                            map.update_property(&property);
                        } else {
                            log_err!("Tried to update map '{id}' but the map doesn't exist");
                        }
                    }
                    PropertyEvent::ToggleOpened(id, group) => {
                        let mut world = self.world.borrow_mut();

                        if let Some(map) = world.get_map_mut(id) {
                            map.toggle_group_open(group);
                        } else {
                            log_err!("Tried to update map '{id}' but the map doesn't exist");
                        }
                    }
                    PropertyEvent::EnableEditing(id, group) => {
                        let mut world = self.world.borrow_mut();

                        if let Some(map) = world.get_map_mut(id) {
                            map.enable_editing(group);
                        } else {
                            log_err!("Tried to enable editing for map '{id}' but the map doesn't exist");
                        }
                    }
                    PropertyEvent::DisableEditing(id, group) => {
                        let mut world = self.world.borrow_mut();

                        if let Some(map) = world.get_map_mut(id) {
                            map.disable_editing(group);
                        } else {
                            log_err!("Tried to disable editing for map '{id}' but the map doesn't exist");
                        }
                    }
					PropertyEvent::ResetEditing => {
						let mut world = self.world.borrow_mut();

						for map in &mut world.tilemaps {
							map.reset_editing();
						}
					}
                    PropertyEvent::AddProperty(id, group, value) => {
                        let mut world = self.world.borrow_mut();

                        if let Some(map) = world.get_map_mut(id) {
                            map.add_property(group, &value);
                        } else {
                            log_err!(
                                "Tried to add property to map '{id}' but the map doesn't exist"
                            );
                        }
                    }
                    PropertyEvent::RenameProperty(id, group, prop_id, new_name) => {
                        let mut world = self.world.borrow_mut();

                        if let Some(map) = world.get_map_mut(id) {
                            map.rename_property(group, &prop_id, new_name);
                        } else {
                            log_err!(
                                "Tried to rename property in map '{id}' but the map doesn't exist"
                            );
                        }
                    }
                    PropertyEvent::RemoveProperty(id, group, prop_id) => {
                        let mut world = self.world.borrow_mut();

                        if let Some(map) = world.get_map_mut(id) {
                            map.remove_property(group, &prop_id);
                        } else {
                            log_err!(
                                "Tried to remove property from map '{id}' but the map doesn't exist"
                            );
                        }
                    }
                }
            }
        }

        Task::none()
    }
}
