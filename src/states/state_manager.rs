use std::collections::VecDeque;

use iced::Task;

use crate::{
    Message,
    log,
    log_err,
    states::map_state::MapState,
    tilemap::tilemap_world::TilemapWorld,
};

pub struct StateManager {
    states: VecDeque<MapState>,
    redo_cache: VecDeque<MapState>,
    max_capacity: usize,
    undo_enabled: bool,
    redo_enabled: bool,
}

impl StateManager {
    pub fn new(max_capacity: usize) -> Self {
        Self {
            states: VecDeque::new(),
            redo_cache: VecDeque::new(),
            max_capacity: max_capacity,
            undo_enabled: false,
            redo_enabled: false,
        }
    }

    pub fn save_state(&mut self, world: &TilemapWorld) {
        let state = MapState::save(&world);

        self.states.push_back(state);

        if !self.redo_cache.is_empty() {
            self.redo_cache.clear();
        }

        self.check_capacity();

        self.update_undo();

        log!("Saved State!");
    }

    pub fn revert_state(&mut self, world: &mut TilemapWorld) -> Task<Message> {
        if self.states.len() < 2 {
            log_err!("Tried to revert state but there was no state to revert");
            return Task::none();
        }

        self.redo_cache.push_front(self.states.pop_back().unwrap());

        let task = self.states.back().unwrap().load(world);

        self.update_undo();
        self.redo_enabled = true;

        log!("Reverted State!");

        task
    }

    pub fn redo_state(&mut self, world: &mut TilemapWorld) -> Task<Message> {
        if self.redo_cache.is_empty() {
            log_err!("Tried to revert state but there was no state to redo");
            return Task::none();
        }

        let state = self.redo_cache.pop_front().unwrap();

        let task = state.load(world);

        self.states.push_back(state);

        self.check_capacity();

        self.update_redo();
        self.undo_enabled = true;

        log!("State redo completed!");

        task
    }

    fn check_capacity(&mut self) {
        if self.max_capacity == 0 {
            return;
        }

        // if over max capacity, don't be
        while self.states.len() > self.max_capacity {
            self.states.pop_front();
        }
    }

    fn update_undo(&mut self) {
        self.undo_enabled = self.states.len() > 1;
    }

    fn update_redo(&mut self) {
        self.redo_enabled = self.redo_cache.len() > 0;
    }
}
