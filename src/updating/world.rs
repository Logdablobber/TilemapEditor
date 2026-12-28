use iced::{ Point, Rectangle, Size, Task, advanced::widget::operate, widget::Id };

use crate::{
    Editor, Message, log, log_err, tilemap::tilemap::Tilemap, updating::{ state::StateEvent::{ self }, tilemap::TilemapEvent, tileset::TilesetEvent }, utils::{ extensions::rectangle::overlaps, globals, id::{ self, ID } }, widgets::{ operations::tilemap_operations, property_editor::property::{HasProperties, PropertyData}, tilemap_canvas::ResizeDrag },
};

#[derive(Debug, Clone)]
pub enum WorldEvent {
    ToggleRandom,
    SetRandom(bool),
    ToggleSelectionMode,
    SetSelectionMode(bool),

    // for when the user scrolls over the zoom threshold
    // this toggles between map & world editing
    OverThreshold(bool),

    AddTilemap,
    AddTilemapAt(i32, i32),

    SelectMap(ID),
    UpdateMap(ResizeDrag, Point, Size),

    /// bool is whether or not it saves at the existing save location, if it exists
    SaveToFile(bool),
    LoadFromFile,

	UpdateProperty(PropertyData),
	ToggleGroupOpen(String)
}

impl Editor {
    pub fn update_world(&mut self, event: WorldEvent) -> Task<Message> {
        match event {
            WorldEvent::ToggleRandom => {
                return self.update(
                    Message::World(WorldEvent::SetRandom(!self.tile_selection.random_enabled))
                );
            }
            WorldEvent::SetRandom(value) => {
                self.tile_selection.random_enabled = value;

                if value {
                    return self.update(Message::Tileset(TilesetEvent::RandomizeSelection));
                }
            }
            WorldEvent::ToggleSelectionMode => {
                return self.update(
                    Message::World(
                        WorldEvent::SetSelectionMode(!self.tile_selection.selection_enabled)
                    )
                );
            }
            WorldEvent::SetSelectionMode(value) => {
                self.tile_selection.selection_enabled = value;

                if value {
                    return self.update(
                        Message::Tileset(TilesetEvent::ClearTilesetSelection(false))
                    );
                } else {
                    return self.update(Message::Tileset(TilesetEvent::UpdateSelection));
                }
            }
            WorldEvent::AddTilemap => {
                return operate(
                    tilemap_operations::set_place_map(Id::new("tilemap canvas"), true)
                ).map(|_| Message::None);
            }
            WorldEvent::AddTilemapAt(x, y) => {
                let map_id;

                {
                    let rect = Rectangle::new(
                        Point::new(x as f32, y as f32),
                        Size::new(
                            (globals::DEFAULT_TILE_WIDTH * globals::DEFAULT_MAP_COLS) as f32,
                            (globals::DEFAULT_TILE_HEIGHT * globals::DEFAULT_MAP_ROWS) as f32
                        )
                    );

                    let mut world = self.world.borrow_mut();

                    let map_rects = world.get_map_rects(None);
                    if rect.overlaps(map_rects) {
                        log_err!("Cannot place map! Overlap occurred");
                        return Task::none();
                    }

                    let mut new_map = Tilemap::new(
                        "New Map".to_string(),
                        ID::unique(),
                        x,
                        y,
                        globals::DEFAULT_MAP_WIDTH,
                        globals::DEFAULT_MAP_HEIGHT,
						self.current_depth,
						vec![],
                        vec![],
					);

                    map_id = new_map.id;

                    new_map.update_layers(&world.layer_definitions, &world.obj_templates);

                    world.add_map(new_map);
                }
                let task = self.update(Message::State(StateEvent::SaveState));
                let task = task.chain(
                    operate(
                        tilemap_operations::set_place_map(Id::new("tilemap canvas"), false)
                    ).map(|_| Message::None)
                );

                return task.chain(self.update(Message::World(WorldEvent::SelectMap(map_id))));
            }
            WorldEvent::OverThreshold(direction) => {
                self.editing_world = !direction;
                log!("Editing world: {}", self.editing_world);
            }
            WorldEvent::SelectMap(id) => {
                let world = self.world.borrow();

                if world.get_map(id).is_some() {
                    self.map_selection.selected_map = Some(id);

                    // don't reset selected layer bc all maps have the same layers
                }
            }
            WorldEvent::UpdateMap(anchor, new_pos, new_size) => {
                if let Some(selected_map_id) = self.map_selection.selected_map {
                    let mut world = self.world.borrow_mut();

                    let map_rects = world.get_map_rects(self.map_selection.selected_map);

                    let map = world.get_map_mut(selected_map_id).unwrap();

                    if Rectangle::new(new_pos, new_size).overlaps(map_rects) {
                        log_err!("Couldn't move rect! overlap found");
                        return Task::none();
                    }

                    map.update_size(anchor, new_pos, new_size);

                    drop(world);
                    return self.update(Message::Tilemap(TilemapEvent::ResetDragSelection));
                }
            }

            WorldEvent::SaveToFile(to_existing) => {
                let res = self.save(to_existing);

                if res.is_err() {
                    log_err!("{:?}", res);
                }
            }
            WorldEvent::LoadFromFile => {
                if let Some(task) = self.load() {
                    return task;
                }
            }

			WorldEvent::UpdateProperty(ref property) => {
				let mut world = self.world.borrow_mut();

				world.update_property(property);
			}
			WorldEvent::ToggleGroupOpen(group) => {
				let mut world = self.world.borrow_mut();

				world.toggle_group_open(group);
			}
        }

        Task::none()
    }
}
