use std::sync::mpsc::{ self, Receiver };

use iced::{ advanced::widget::{ Operation, operation::Outcome }, widget::Id };

use crate::{ brush::tile_brush::TileBrush, widgets::tilemap_canvas::TilemapState };

pub fn set_brush(target: Id, brush: Box<dyn TileBrush>) -> impl Operation<()> + Send {
    struct GetBrush {
        target: Id,
        reciever: Receiver<Box<dyn TileBrush>>,
    }

    impl Operation<()> for GetBrush {
        fn custom(
            &mut self,
            id: Option<&Id>,
            _bounds: iced::Rectangle,
            state: &mut dyn std::any::Any
        ) {
            if let Some(id) = id && *id == self.target {
                if let Some(tilemap) = state.downcast_mut::<TilemapState>() {
                    let brush_res = self.reciever.try_recv();

                    if let Ok(brush) = brush_res {
                        tilemap.brush = Some(brush);
                    }
                }
            }
        }

        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<()>)) {
            operate(self);
        }

        fn finish(&self) -> Outcome<()> {
            Outcome::None
        }
    }

    let (tx, rx) = mpsc::sync_channel(1);

    let _ = tx.try_send(brush);

    GetBrush {
        target: target,
        reciever: rx,
    }
}

pub fn start_dragging(target: Id) -> impl Operation<()> + Send {
    struct StartDragging {
        target: Id,
    }

    impl Operation<()> for StartDragging {
        fn custom(
            &mut self,
            id: Option<&Id>,
            _bounds: iced::Rectangle,
            state: &mut dyn std::any::Any
        ) {
            if let Some(id) = id && *id == self.target {
                if let Some(tilemap) = state.downcast_mut::<TilemapState>() {
                    tilemap.start_dragging();
                }
            }
        }

        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<()>)) {
            operate(self);
        }

        fn finish(&self) -> Outcome<()> {
            Outcome::None
        }
    }

    StartDragging {
        target: target,
    }
}

pub fn set_place_map(target: Id, value: bool) -> impl Operation<()> + Send {
    struct PlaceMap {
        target: Id,
        value: bool,
    }

    impl Operation<()> for PlaceMap {
        fn custom(
            &mut self,
            id: Option<&Id>,
            _bounds: iced::Rectangle,
            state: &mut dyn std::any::Any
        ) {
            if let Some(id) = id && *id == self.target {
                if let Some(tilemap) = state.downcast_mut::<TilemapState>() {
                    tilemap.set_placing_map(self.value);
                }
            }
        }

        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<()>)) {
            operate(self);
        }

        fn finish(&self) -> Outcome<()> {
            Outcome::None
        }
    }

    PlaceMap {
        target: target,
        value: value,
    }
}
