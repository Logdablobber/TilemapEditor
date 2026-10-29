use std::{ cell::RefCell, cmp::{ max, min }, rc::Rc };

use iced::{
    Color,
    Length,
    Point,
    Rectangle,
    Renderer,
    Size,
    Theme,
    Vector,
    advanced::{
        Renderer as _,
        Widget,
        graphics::geometry::{ self, Renderer as _, frame::Backend as _ },
        layout,
        widget,
    },
    keyboard::key::Named,
    mouse,
    widget::{ Id, canvas },
};

use crate::{
    Message,
    TilemapEvent,
    brush::tile_brush::TileBrush,
    tile_selection::TileSelection,
    tilemap::{
        tilemap::Tilemap,
        tilemap_layer::{ LayerData, TileLayer, TilemapLayer },
        tilemap_world::TilemapWorld,
    },
    tilesets::tileset_collection::TilesetCollection,
    updating::{
        state::StateEvent,
        tilemap::TilemapEvent::MoveSelection,
        tileset::TilesetEvent,
        world::WorldEvent::{ self, AddTilemapAt },
    },
    utils::{
        clipboard_funcs,
        extensions::{
            point::{ as_vector, distance_squared },
            rectangle::get_overlaps as _,
            vector::as_point,
        },
        globals,
        id::ID,
    },
};

#[derive(Debug)]
pub struct TilemapCanvas {
    id: Id,
    style: TilemapStyle,
    world: Rc<RefCell<TilemapWorld>>,
    tile_selection: TileSelection,
    map_selection: MapSelectionState,
    editing_world: bool,
}

impl<'a> Widget<Message, Theme, iced::Renderer> for TilemapCanvas {
    fn size(&self) -> Size<Length> {
        return Size::new(Length::Fill, Length::Fill);
    }

    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        struct Marker;
        return widget::tree::Tag::of::<Marker>();
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(TilemapState::default())
    }

    fn layout(
        &mut self,
        _tree: &mut iced::advanced::widget::Tree,
        _renderer: &iced::Renderer,
        _limits: &iced::advanced::layout::Limits
    ) -> iced::advanced::layout::Node {
        let world = self.world.borrow();

        let rect = world.get_rect();

        return layout::Node::new(rect.size()).move_to(rect.position());
    }

    fn mouse_interaction(
        &self,
        _tree: &widget::Tree,
        _layout: layout::Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer
    ) -> mouse::Interaction {
        let cursor_pos = cursor.position();
        if cursor_pos.is_none() {
            return iced::advanced::mouse::Interaction::None;
        }
        let cursor_pos = cursor_pos.unwrap();

        match self.is_over_selected(cursor_pos) {
            ResizeDrag::TopLeft => mouse::Interaction::ResizingDiagonallyDown,
            ResizeDrag::Top => mouse::Interaction::ResizingVertically,
            ResizeDrag::TopRight => mouse::Interaction::ResizingDiagonallyUp,

            ResizeDrag::Left => mouse::Interaction::ResizingHorizontally,
            ResizeDrag::Center if self.editing_world => mouse::Interaction::AllScroll,
            ResizeDrag::Right => mouse::Interaction::ResizingHorizontally,

            ResizeDrag::BottomLeft => mouse::Interaction::ResizingDiagonallyUp,
            ResizeDrag::Bottom => mouse::Interaction::ResizingVertically,
            ResizeDrag::BottomRight => mouse::Interaction::ResizingDiagonallyDown,

            _ => mouse::Interaction::None,
        }
    }

    fn draw(
        &self,
        tree: &iced::advanced::widget::Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        _style: &iced::advanced::renderer::Style,
        _layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        viewport: &Rectangle
    ) {
        let state = tree.state.downcast_ref::<TilemapState>();

        let world = self.world.borrow();

        self.draw_background(renderer, theme, viewport, &world);

        // draw foreground
        renderer.with_layer(*viewport, |renderer| {
            for map in &world.tilemaps {
                let map_pos = Vector::new(map.x as f32, map.y as f32);
                let map_size = Size::new(map.width as f32, map.height as f32);

                if
                    map_pos.x > viewport.x + viewport.width ||
                    map_pos.y > viewport.y + viewport.height ||
                    map_pos.x + map_size.width < viewport.x ||
                    map_pos.y + map_size.height < viewport.y
                {
                    continue;
                }

                let selection_color = (self.style.selection_color)(theme);

                renderer.with_translation(map_pos, |renderer| {
                    let selected = if
                        let Some(selected_map) = self.map_selection.selected_map &&
                        !state.placing_map &&
                        selected_map == map.id
                    {
                        true
                    } else {
                        false
                    };

                    let mut frame = renderer.new_frame(*viewport - map_pos);

                    // draw layer backdrop
                    frame.fill_rectangle(
                        Point::ORIGIN,
                        map_size,
                        (self.style
                            .layer_background_color)(theme)
                            .scale_alpha(if selected { 1.0 } else { 0.3 })
                    );

                    if
                        !self.editing_world &&
                        let Some(selected_layer_id) = self.map_selection.selected_layer &&
                        let Some(layer) = map.get_layer(selected_layer_id).unwrap().tile_layer()
                    {
                        // clip to map borders
                        let mut grid_frame = renderer.new_frame(
                            Rectangle::new(Point::ORIGIN, map_size)
                        );

                        let gridline_stroke = geometry::Stroke
                            ::default()
                            .with_color((self.style.layer_gridline_color)(theme))
                            .with_width(self.style.layer_gridline_width);

                        let tile_width = layer.get_tile_width();
                        let tile_height = layer.get_tile_height();

                        // vertical gridlines
                        for x in 0..=layer.cols {
                            let x1 = (x as f32) * (tile_width as f32);

                            let line = geometry::Path::line(
                                Point::new(x1, 0.0),
                                Point::new(x1, map_size.height)
                            );

                            grid_frame.stroke(&line, gridline_stroke);
                        }

                        // horizontal gridlines
                        for y in 0..=layer.rows {
                            let y1 = (y as f32) * (tile_height as f32);

                            let line = geometry::Path::line(
                                Point::new(0.0, y1),
                                Point::new(map_size.width, y1)
                            );

                            grid_frame.stroke(&line, gridline_stroke);
                        }

                        frame.paste(grid_frame);
                    }

                    let border_stroke = geometry::Stroke
                        ::default()
                        .with_color((self.style.layer_gridline_color)(theme))
                        .with_width(self.style.layer_gridline_width * 2.0);
                    frame.stroke_rectangle(Point::ORIGIN, map_size, border_stroke);

                    renderer.draw_geometry(frame.into_geometry());

                    for layer in &map.layers {
                        renderer.with_layer(*viewport - map_pos, |renderer| {
                            self.draw_layer(
                                renderer,
                                state,
                                &self.world.borrow().tilesets,
                                layer,
                                selected,
                                &(*viewport - map_pos)
                            );
                        });
                    }

                    if
                        !self.editing_world &&
                        !state.placing_map &&
                        state.dragging_map == ResizeDrag::None &&
                        let Some(selected_layer_id) = self.map_selection.selected_layer &&
                        let Some(layer) = map.get_layer(selected_layer_id).unwrap().tile_layer()
                    {
                        let tile_width = layer.get_tile_width();
                        let tile_height = layer.get_tile_height();

                        // temp selection rect
                        if
                            self.tile_selection.selection_enabled &&
                            !state.dragging_selection &&
                            let Some(pressed_x) = state.pressed_tile_x &&
                            let Some(pressed_y) = state.pressed_tile_y &&
                            let Some(mouse_x) = state.mouse_tile_x &&
                            let Some(mouse_y) = state.mouse_tile_y &&
                            (mouse_x != pressed_x || mouse_y != pressed_y)
                        {
                            renderer.with_layer(*viewport - map_pos, |renderer| {
                                let mut frame = renderer.new_frame(
                                    Rectangle::new(Point::ORIGIN, map_size)
                                );

                                let start_x = max(min(pressed_x, mouse_x), 0) as usize;
                                let start_y = max(min(pressed_y, mouse_y), 0) as usize;
                                let size_x = min(
                                    (mouse_x.abs_diff(pressed_x) + 1) as usize,
                                    layer.cols - start_x
                                );
                                let size_y = min(
                                    (mouse_y.abs_diff(pressed_y) + 1) as usize,
                                    layer.rows - start_y
                                );

                                println!(
                                    "{:?}, {:?}",
                                    Point::new(
                                        (start_x * tile_width) as f32,
                                        (start_y * tile_height) as f32
                                    ),
                                    Size::new(
                                        (size_x * tile_width) as f32,
                                        (size_y * tile_height) as f32
                                    )
                                );

                                frame.stroke_rectangle(
                                    Point::new(
                                        (start_x * tile_width) as f32,
                                        (start_y * tile_height) as f32
                                    ),
                                    Size::new(
                                        (size_x * tile_width) as f32,
                                        (size_y * tile_height) as f32
                                    ),
                                    geometry::Stroke
                                        ::default()
                                        .with_color(selection_color)
                                        .with_width(self.style.layer_gridline_width)
                                );

                                renderer.draw_geometry(frame.into_geometry());
                            });
                        }

                        // temp selection rect
                        if
                            let Some(start_x) = self.tile_selection.selection_start_x &&
                            let Some(start_y) = self.tile_selection.selection_start_y &&
                            let Some(width) = self.tile_selection.selection_width &&
                            let Some(height) = self.tile_selection.selection_height
                        {
                            renderer.with_layer(*viewport - map_pos, |renderer| {
                                let mut frame = renderer.new_frame(
                                    Rectangle::new(Point::ORIGIN, map_size)
                                );

                                frame.stroke_rectangle(
                                    Point::new(
                                        (start_x * tile_width) as f32,
                                        (start_y * tile_height) as f32
                                    ),
                                    Size::new(
                                        (width * tile_width) as f32,
                                        (height * tile_height) as f32
                                    ),
                                    geometry::Stroke
                                        ::default()
                                        .with_color(selection_color)
                                        .with_width(self.style.layer_gridline_width * 2.0)
                                );

                                renderer.draw_geometry(frame.into_geometry());
                            });
                        }
                    }

                    if selected && !state.placing_map && let Some(cursor_pos) = cursor.position() {
                        // the default case is used to draw the borders
                        // while the user's mouse is not pressed
                        let mouse_x_f32 = (cursor_pos.x as f32) - map_pos.x;
                        let mouse_y_f32 = (cursor_pos.y as f32) - map_pos.y;

                        let pressed_x_f32 =
                            (state.pressed_x.unwrap_or_default() as f32) - map_pos.x;
                        let pressed_y_f32 =
                            (state.pressed_y.unwrap_or_default() as f32) - map_pos.y;

                        let mut tile_width = None;
                        let mut tile_height = None;
                        if
                            let Some(selected_layer_id) = self.map_selection.selected_layer &&
                            let Some(layer) = map.get_layer(selected_layer_id).unwrap().tile_layer()
                        {
                            tile_width = Some(layer.get_tile_width() as f32);
                            tile_height = Some(layer.get_tile_height() as f32);
                        }

                        let drag_rect = Self::get_drag_rect(
                            state.dragging_map,
                            pressed_x_f32,
                            pressed_y_f32,
                            mouse_x_f32,
                            mouse_y_f32,
                            tile_width,
                            tile_height,
                            map_size
                        );

                        renderer.with_layer(*viewport - map_pos, |renderer| {
                            let mut frame = renderer.new_frame(*viewport - map_pos);

                            // draw border
                            let border_stroke = geometry::Stroke
                                ::default()
                                .with_color(selection_color)
                                .with_width(self.style.drag_border_width);

                            let border_rect = geometry::Path::rectangle(
                                drag_rect.position(),
                                drag_rect.size()
                            );

                            frame.stroke(&border_rect, border_stroke);

                            const OFFSET: f32 =
                                globals::RESIZE_NODE_RADIUS + globals::RESIZE_NODE_OFFSET;

                            let top_left_drag = geometry::Path::circle(
                                drag_rect.position() + Vector::new(-OFFSET, -OFFSET),
                                globals::RESIZE_NODE_RADIUS
                            );
                            let top_drag = geometry::Path::circle(
                                drag_rect.position() + Vector::new(drag_rect.width * 0.5, -OFFSET),
                                globals::RESIZE_NODE_RADIUS
                            );
                            let top_right_drag = geometry::Path::circle(
                                drag_rect.position() +
                                    Vector::new(drag_rect.width + OFFSET, -OFFSET),
                                globals::RESIZE_NODE_RADIUS
                            );

                            let left_drag = geometry::Path::circle(
                                drag_rect.position() + Vector::new(-OFFSET, drag_rect.height * 0.5),
                                -globals::RESIZE_NODE_RADIUS
                            );
                            let right_drag = geometry::Path::circle(
                                drag_rect.position() +
                                    Vector::new(drag_rect.width + OFFSET, drag_rect.height * 0.5),
                                -globals::RESIZE_NODE_RADIUS
                            );

                            let bottom_left_drag = geometry::Path::circle(
                                drag_rect.position() +
                                    Vector::new(-OFFSET, drag_rect.height + OFFSET),
                                globals::RESIZE_NODE_RADIUS
                            );
                            let bottom_drag = geometry::Path::circle(
                                drag_rect.position() +
                                    Vector::new(drag_rect.width * 0.5, drag_rect.height + OFFSET),
                                globals::RESIZE_NODE_RADIUS
                            );
                            let bottom_right_drag = geometry::Path::circle(
                                drag_rect.position() +
                                    Vector::new(
                                        drag_rect.width + OFFSET,
                                        drag_rect.height + OFFSET
                                    ),
                                globals::RESIZE_NODE_RADIUS
                            );

                            frame.fill(&top_left_drag, selection_color);
                            frame.fill(&top_drag, selection_color);
                            frame.fill(&top_right_drag, selection_color);

                            frame.fill(&left_drag, selection_color);
                            frame.fill(&right_drag, selection_color);

                            frame.fill(&bottom_left_drag, selection_color);
                            frame.fill(&bottom_drag, selection_color);
                            frame.fill(&bottom_right_drag, selection_color);

                            renderer.draw_geometry(frame.into_geometry());
                        });

                        let map_rects = world.get_map_rects(Some(map.id));

                        let overlaps = (drag_rect + map_pos).get_overlaps(map_rects);

                        if !overlaps.is_empty() {
                            renderer.with_translation(-map_pos, |renderer| {
                                renderer.with_layer(*viewport, |renderer| {
                                    let mut frame = renderer.new_frame(*viewport);

                                    let fill = (self.style.overlap_color)(theme);
                                    let stroke = geometry::Stroke
                                        ::default()
                                        .with_color((self.style.overlap_border_color)(theme))
                                        .with_width(self.style.overlap_border_width);

                                    for overlap in overlaps {
                                        frame.fill_rectangle(
                                            overlap.position(),
                                            overlap.size(),
                                            fill
                                        );
                                        frame.stroke_rectangle(
                                            overlap.position(),
                                            overlap.size(),
                                            stroke
                                        );
                                    }

                                    renderer.draw_geometry(frame.into_geometry());
                                });
                            });
                        }
                    }
                });
            }

            if state.placing_map && let Some(cursor_pos) = cursor.position() {
                self.draw_map_placement(renderer, theme, &world, cursor_pos, viewport);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &iced::Event,
        _layout: layout::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        _renderer: &iced::Renderer,
        clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>,
        _viewport: &Rectangle
    ) {
        let state = tree.state.downcast_mut::<TilemapState>();

        match event {
            iced::Event::Mouse(mouse_event) => {
                match mouse_event {
                    iced::mouse::Event::ButtonPressed(button) => {
                        match button {
                            iced::mouse::Button::Left => {
                                state.left_down = true;

                                if let Some(cursor_pos) = cursor.position() {
                                    state.pressed_x = Some(cursor_pos.x);
                                    state.pressed_y = Some(cursor_pos.y);

                                    let resize_drag = self.is_over_selected(cursor_pos);

                                    if
                                        resize_drag != ResizeDrag::None &&
                                        (self.editing_world || resize_drag != ResizeDrag::Center)
                                    {
                                        state.dragging_map = resize_drag;
                                    } else if resize_drag == ResizeDrag::None {
                                        let world = self.world.clone();
                                        let mut world = world.borrow_mut();

                                        for map in &mut world.tilemaps {
                                            let map_rect = map.get_rect();

                                            if map_rect.contains(cursor_pos) {
                                                shell.publish(
                                                    Message::World(WorldEvent::SelectMap(map.id))
                                                );
                                                state.over_map = true;

                                                if self.editing_world {
                                                    state.dragging_map = ResizeDrag::Center;

                                                    self.update_cursor_pos(
                                                        state,
                                                        shell,
                                                        cursor_pos,
                                                        map,
                                                        None
                                                    );
                                                }
                                                break;
                                            }
                                        }
                                    }
                                }

                                if
                                    let Some(mouse_x) = state.mouse_tile_x &&
                                    let Some(mouse_y) = state.mouse_tile_y
                                {
                                    state.pressed_tile_x = state.mouse_tile_x;
                                    state.pressed_tile_y = state.mouse_tile_y;

                                    if
                                        state.over_map &&
                                        state.dragging_map == ResizeDrag::None &&
                                        !self.editing_world
                                    {
                                        // check if we should start dragging the selection
                                        if
                                            self.tile_selection.selection_enabled &&
                                            !state.dragging_selection &&
                                            self.tile_selection.selection_start_x.is_some() &&
                                            Self::is_in_selection(
                                                mouse_x as usize,
                                                mouse_y as usize,
                                                &self.tile_selection
                                            )
                                        {
                                            state.dragging_selection = true;
                                            if self.tile_selection.selected_tiles.is_empty() {
                                                shell.publish(
                                                    Message::Tilemap(TilemapEvent::PickupSelection)
                                                );
                                            }
                                            return;
                                        }

                                        // initialize brush and run mouse_down fn
                                        if
                                            !state.right_down &&
                                            !self.tile_selection.selection_enabled &&
                                            state.brush.is_some()
                                        {
                                            self.update_brush_state(
                                                state,
                                                |brush, layer, mouse_pos, selection| {
                                                    brush.mouse_down(layer, mouse_pos, selection);

                                                    brush.draw(layer, mouse_pos, selection);
                                                }
                                            );
                                        }
                                    }
                                }
                                return;
                            }
                            iced::mouse::Button::Right if !self.editing_world => {
                                state.right_down = true;
                                if
                                    state.over_map &&
                                    let Some(mouse_x) = state.mouse_tile_x &&
                                    let Some(mouse_y) = state.mouse_tile_y &&
                                    !self.tile_selection.selection_enabled
                                {
                                    self.update_brush_state(
                                        state,
                                        |brush, layer, mouse_pos, selection| {
                                            brush.mouse_up(layer, mouse_pos, selection);
                                        }
                                    );

                                    shell.publish(
                                        Message::Tilemap(
                                            TilemapEvent::EraseTile(
                                                mouse_x as usize,
                                                mouse_y as usize
                                            )
                                        )
                                    );
                                }

                                state.pressed_tile_x = None;
                                state.pressed_tile_y = None;
                                shell.request_redraw();
                                return;
                            }
                            _ => {}
                        }
                    }
                    iced::mouse::Event::ButtonReleased(button) => {
                        match button {
                            iced::mouse::Button::Left if
                                state.dragging_map != ResizeDrag::None &&
                                !state.placing_map
                            => {
                                if
                                    let Some(pressed_x) = state.pressed_x &&
                                    let Some(pressed_y) = state.pressed_y &&
                                    let Some(cursor_pos) = cursor.position() &&
                                    let Some(selected_map_id) = self.map_selection.selected_map
                                {
                                    let world = self.world.clone();
                                    let mut world = world.borrow_mut();
                                    let map = world.get_map_mut(selected_map_id).unwrap();

                                    let map_size = Size::new(map.width as f32, map.height as f32);

                                    let mut tile_width = None;
                                    let mut tile_height = None;
                                    if
                                        let Some(selected_layer_id) =
                                            self.map_selection.selected_layer &&
                                        let Some(layer) = map
                                            .get_layer(selected_layer_id)
                                            .unwrap()
                                            .tile_layer()
                                    {
                                        tile_width = Some(layer.get_tile_width() as f32);
                                        tile_height = Some(layer.get_tile_height() as f32);
                                    }

                                    let drag_rect = Self::get_drag_rect(
                                        state.dragging_map,
                                        pressed_x - (map.x as f32),
                                        pressed_y - (map.y as f32),
                                        cursor_pos.x - (map.x as f32),
                                        (cursor_pos.y as f32) - (map.y as f32),
                                        tile_width,
                                        tile_height,
                                        map_size
                                    );

                                    shell.publish(
                                        Message::World(
                                            WorldEvent::UpdateMap(
                                                state.dragging_map,
                                                drag_rect.position() +
                                                    Vector::new(map.x as f32, map.y as f32),
                                                drag_rect.size()
                                            )
                                        )
                                    );
                                    shell.publish(Message::State(StateEvent::SaveState));

                                    if let Some(cursor_pos) = cursor.position() {
                                        self.update_cursor_pos(
                                            state,
                                            shell,
                                            cursor_pos,
                                            map,
                                            Some(drag_rect.position().as_vector())
                                        );
                                    }
                                }

                                state.left_down = false;

                                state.dragging_map = ResizeDrag::None;

                                state.pressed_tile_x = None;
                                state.pressed_tile_y = None;
                                state.pressed_x = None;
                                state.pressed_y = None;
                            }
                            iced::mouse::Button::Left if
                                state.dragging_map == ResizeDrag::None &&
                                !state.placing_map
                            => {
                                state.left_down = false;

                                if
                                    state.over_map &&
                                    let Some(mouse_x) = state.mouse_tile_x &&
                                    let Some(mouse_y) = state.mouse_tile_y
                                {
                                    if self.tile_selection.selection_enabled && !self.editing_world {
                                        // drop selection
                                        if state.dragging_selection {
                                            if
                                                mouse_x >= 0 &&
                                                mouse_y >= 0 &&
                                                !Self::is_in_selection(
                                                    mouse_x as usize,
                                                    mouse_y as usize,
                                                    &self.tile_selection
                                                )
                                            {
                                                shell.publish(
                                                    Message::Tilemap(
                                                        TilemapEvent::SetTile(
                                                            self.tile_selection.selection_start_x.unwrap(),
                                                            self.tile_selection.selection_start_y.unwrap()
                                                        )
                                                    )
                                                );
                                                shell.publish(
                                                    Message::Tilemap(
                                                        TilemapEvent::ResetDragSelection
                                                    )
                                                );

                                                state.dragging_selection = false;

                                                shell.publish(
                                                    Message::State(StateEvent::SaveState)
                                                );
                                            }
                                        } else if
                                            // discard selection
                                            let Some(pressed_x) = state.pressed_tile_x &&
                                            let Some(pressed_y) = state.pressed_tile_y
                                        {
                                            if mouse_x == pressed_x && mouse_y == pressed_y {
                                                shell.publish(
                                                    Message::Tilemap(
                                                        TilemapEvent::ResetDragSelection
                                                    )
                                                );
                                            } else if
                                                // create selection
                                                let Some(selected_map_id) =
                                                    self.map_selection.selected_map &&
                                                let Some(selected_layer_id) =
                                                    self.map_selection.selected_layer &&
                                                let Some(layer) = self.world
                                                    .borrow()
                                                    .get_map(selected_map_id)
                                                    .unwrap()
                                                    .get_layer(selected_layer_id)
                                                    .unwrap()
                                                    .tile_layer()
                                            {
                                                let start_x = max(
                                                    min(pressed_x, mouse_x),
                                                    0
                                                ) as usize;
                                                let start_y = max(
                                                    min(mouse_y, pressed_y),
                                                    0
                                                ) as usize;
                                                let width = min(
                                                    (mouse_x.abs_diff(pressed_x) + 1) as usize,
                                                    layer.cols - start_x
                                                );
                                                let height = min(
                                                    (mouse_y.abs_diff(pressed_y) + 1) as usize,
                                                    layer.rows - start_y
                                                );

                                                shell.publish(
                                                    Message::Tilemap(
                                                        TilemapEvent::SetDragSelection(
                                                            start_x,
                                                            start_y,
                                                            width,
                                                            height
                                                        )
                                                    )
                                                );
                                            }
                                        }
                                    } else if
                                        !self.editing_world &&
                                        !self.tile_selection.selected_tiles.is_empty()
                                    {
                                        self.update_brush_state(
                                            state,
                                            |brush, layer, mouse_pos, selection| {
                                                brush.mouse_up(layer, mouse_pos, selection);
                                            }
                                        );

                                        // save the state when the player stops drawing
                                        shell.publish(Message::State(StateEvent::SaveState));
                                    }
                                } else if state.dragging_selection {
                                    shell.publish(
                                        Message::Tilemap(
                                            TilemapEvent::SetTile(
                                                self.tile_selection.selection_start_x.unwrap(),
                                                self.tile_selection.selection_start_y.unwrap()
                                            )
                                        )
                                    );
                                    shell.publish(
                                        Message::Tilemap(TilemapEvent::ResetDragSelection)
                                    );

                                    state.dragging_selection = false;

                                    shell.publish(Message::State(StateEvent::SaveState));
                                } else if self.tile_selection.selection_start_x.is_some() {
                                    shell.publish(
                                        Message::Tilemap(TilemapEvent::ResetDragSelection)
                                    );
                                }

                                state.pressed_tile_x = None;
                                state.pressed_tile_y = None;
                                state.pressed_x = None;
                                state.pressed_y = None;
                                shell.request_redraw();
                                return;
                            }
                            iced::mouse::Button::Left if state.placing_map => {
                                if let Some(cursor_pos) = cursor.position() {
                                    let world = self.world.borrow();

                                    let tile_size;
                                    if
                                        let Some(selected_map_id) =
                                            self.map_selection.selected_map &&
                                        let Some(selected_layer_id) =
                                            self.map_selection.selected_layer &&
                                        let Some(layer) = world
                                            .get_map(selected_map_id)
                                            .unwrap()
                                            .get_layer(selected_layer_id)
                                            .unwrap()
                                            .tile_layer()
                                    {
                                        tile_size = Size::new(
                                            layer.get_tile_width() as f32,
                                            layer.get_tile_height() as f32
                                        );
                                    } else {
                                        tile_size = Size::new(
                                            globals::DEFAULT_TILE_WIDTH as f32,
                                            globals::DEFAULT_TILE_HEIGHT as f32
                                        );
                                    }

                                    let map_size = Size::new(
                                        globals::DEFAULT_MAP_COLS as f32,
                                        globals::DEFAULT_MAP_ROWS as f32
                                    );

                                    let map_pos = Point::new(
                                        (
                                            cursor_pos.x / tile_size.width -
                                            map_size.width * 0.5
                                        ).floor() * tile_size.width,
                                        (
                                            cursor_pos.y / tile_size.height -
                                            map_size.height * 0.5
                                        ).floor() * tile_size.height
                                    );

                                    shell.publish(
                                        Message::World(
                                            AddTilemapAt(map_pos.x as i32, map_pos.y as i32)
                                        )
                                    );
                                }

                                state.pressed_x = None;
                                state.pressed_y = None;
                            }
                            iced::mouse::Button::Right => {
                                state.right_down = false;

                                if
                                    !self.tile_selection.selection_enabled &&
                                    state.mouse_tile_x.is_some() &&
                                    !self.editing_world
                                {
                                    // save the state when the player stops drawing
                                    shell.publish(Message::State(StateEvent::SaveState));
                                }
                                return;
                            }
                            _ => {}
                        }
                    }
                    iced::mouse::Event::CursorMoved { position } => {
                        if state.placing_map || state.dragging_map != ResizeDrag::None {
                            shell.request_redraw();
                        }

                        if let Some(selected_map_id) = self.map_selection.selected_map {
                            let world = self.world.clone();
                            let mut world = world.borrow_mut();
                            let map = world.get_map_mut(selected_map_id).unwrap();

                            self.update_cursor_pos(state, shell, *position, map, None);
                        }
                    }
                    mouse::Event::CursorLeft => {
                        state.mouse_tile_x = None;
                        state.mouse_tile_y = None;
                        shell.request_redraw();
                    }
                    _ => {}
                }
            }
            iced::Event::Keyboard(keyboard_event) => {
                match keyboard_event {
                    iced::keyboard::Event::KeyPressed {
                        key,
                        modified_key: _,
                        physical_key: _,
                        location: _,
                        modifiers,
                        text: _,
                        repeat: _,
                    } => {
                        match key {
                            iced::keyboard::key::Key::Character(c) => {
                                match c.as_str() {
                                    "c" if modifiers.control() => {
                                        if
                                            self.tile_selection.selection_enabled &&
                                            !state.dragging_selection &&
                                            let Some(selected_map_id) =
                                                self.map_selection.selected_map &&
                                            let Some(selected_layer_id) =
                                                self.map_selection.selected_layer &&
                                            let Some(start_x) =
                                                self.tile_selection.selection_start_x &&
                                            let Some(start_y) =
                                                self.tile_selection.selection_start_y &&
                                            let Some(width) = self.tile_selection.selection_width &&
                                            let Some(height) = self.tile_selection.selection_height
                                        {
                                            let mut world = self.world.borrow_mut();

                                            let selected_tiles = world.get_tiles(
                                                selected_map_id,
                                                selected_layer_id,
                                                start_x,
                                                start_y,
                                                width,
                                                height,
                                                None
                                            );

                                            if let Some(tiles) = selected_tiles {
                                                clipboard_funcs::save_tiles(
                                                    clipboard,
                                                    &tiles,
                                                    &world.tilesets
                                                );
                                            }
                                        }
                                    }
                                    "x" if modifiers.control() => {
                                        if
                                            self.tile_selection.selection_enabled &&
                                            !state.dragging_selection &&
                                            let Some(selected_map_id) =
                                                self.map_selection.selected_map &&
                                            let Some(selected_layer_id) =
                                                self.map_selection.selected_layer &&
                                            let Some(start_x) =
                                                self.tile_selection.selection_start_x &&
                                            let Some(start_y) =
                                                self.tile_selection.selection_start_y &&
                                            let Some(width) = self.tile_selection.selection_width &&
                                            let Some(height) = self.tile_selection.selection_height
                                        {
                                            let mut world = self.world.borrow_mut();

                                            let selected_tiles = world.get_tiles(
                                                selected_map_id,
                                                selected_layer_id,
                                                start_x,
                                                start_y,
                                                width,
                                                height,
                                                None
                                            );

                                            if let Some(tiles) = selected_tiles {
                                                clipboard_funcs::save_tiles(
                                                    clipboard,
                                                    &tiles,
                                                    &world.tilesets
                                                );

                                                shell.publish(
                                                    Message::Tilemap(
                                                        TilemapEvent::ClearTiles(
                                                            start_x,
                                                            start_y,
                                                            width,
                                                            height
                                                        )
                                                    )
                                                );
                                            }
                                        }
                                    }
                                    "v" if modifiers.control() => {
                                        if
                                            !state.dragging_selection &&
                                            self.map_selection.selected_map.is_some() &&
                                            self.map_selection.selected_layer.is_some()
                                        {
                                            let clipboard_items =
                                                clipboard_funcs::read_tiles(clipboard);

                                            if let Some(new_selection) = clipboard_items {
                                                shell.publish(
                                                    Message::Tileset(
                                                        TilesetEvent::LoadTiles(new_selection)
                                                    )
                                                );
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            iced::keyboard::Key::Named(key) => {
                                match key {
                                    Named::Escape => {
                                        state.placing_map = false;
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
    }

    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: layout::Layout<'_>,
        _renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation
    ) {
        let bounds = layout.bounds();

        let state = tree.state.downcast_mut::<TilemapState>();

        operation.custom(Some(&self.id), bounds, state);
    }
}

impl<'a> TilemapCanvas {
    pub fn view(
        id: Id,
        world: Rc<RefCell<TilemapWorld>>,
        selection: TileSelection,
        map_selection: MapSelectionState,
        editing_world: bool
    ) -> TilemapCanvas {
        TilemapCanvas {
            id: id,
            world: world,
            tile_selection: selection,
            map_selection: map_selection,
            editing_world: editing_world,
            style: Default::default(),
        }
    }

    #[allow(unused)]
    pub fn style(mut self, style: TilemapStyle) -> Self {
        self.style = style;

        self
    }

    fn draw_background(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        viewport: &Rectangle,
        world: &TilemapWorld
    ) {
        // draw background
        renderer.with_layer(*viewport, |renderer| {
            let background_line_stroke = geometry::Stroke
                ::default()
                .with_color((self.style.background_line_color)(theme));

            let mut frame = renderer.new_frame(*viewport);

            let viewport_right = viewport.x + viewport.width;
            let viewport_bottom = viewport.y + viewport.height;

            let x_axis_line = geometry::Path::line(
                Point::new(viewport.x, 0.0),
                Point::new(viewport_right, 0.0)
            );
            let y_axis_line = geometry::Path::line(
                Point::new(0.0, viewport.y),
                Point::new(0.0, viewport_bottom)
            );

            frame.stroke(
                &x_axis_line,
                background_line_stroke.with_width(self.style.axis_line_width)
            );
            frame.stroke(
                &y_axis_line,
                background_line_stroke.with_width(self.style.axis_line_width)
            );

            let (tile_width, tile_height);
            if
                let Some(selected_map_id) = self.map_selection.selected_map &&
                let Some(selected_layer_id) = self.map_selection.selected_layer &&
                let Some(layer) = world
                    .get_map(selected_map_id)
                    .unwrap()
                    .get_layer(selected_layer_id)
                    .unwrap()
                    .tile_layer()
            {
                tile_width = layer.get_tile_width() as f32;
                tile_height = layer.get_tile_height() as f32;
            } else {
                tile_width = globals::DEFAULT_TILE_WIDTH as f32;
                tile_height = globals::DEFAULT_TILE_HEIGHT as f32;
            }

            let h_gridline_count = (viewport.width / tile_width).ceil() as usize;
            let v_gridline_count = (viewport.height / tile_height).ceil() as usize;

            // drawing infinite lines is bad :p
            if
                tile_width >= 8.0 &&
                tile_height >= 8.0 &&
                h_gridline_count * v_gridline_count <= self.style.max_grid_lines
            {
                let mut horizontal_stroke = background_line_stroke.with_width(
                    self.style.grid_line_width
                );
                let h_segments = [
                    self.style.grid_line_length,
                    tile_width - self.style.grid_line_length,
                ];
                horizontal_stroke.line_dash = geometry::LineDash {
                    segments: &h_segments,
                    offset: 0,
                };

                let mut vertical_stroke = background_line_stroke.with_width(
                    self.style.grid_line_width
                );
                let v_segments = [
                    self.style.grid_line_length,
                    tile_height - self.style.grid_line_length,
                ];
                vertical_stroke.line_dash = geometry::LineDash { segments: &v_segments, offset: 0 };

                let left = viewport.x - (viewport.x % tile_width);
                let top = viewport.y - (viewport.y % tile_height);

                let gridline_offset = -self.style.grid_line_length * 0.5;

                for y in 0..v_gridline_count {
                    let y_pos = (y as f32) * tile_height + top;

                    let line = geometry::Path::line(
                        Point::new(left + gridline_offset, y_pos),
                        Point::new(viewport_right, y_pos)
                    );

                    frame.stroke(&line, horizontal_stroke);
                }

                for x in 0..h_gridline_count {
                    let x_pos = (x as f32) * tile_width + left;

                    let line = geometry::Path::line(
                        Point::new(x_pos, top + gridline_offset),
                        Point::new(x_pos, viewport_bottom)
                    );

                    frame.stroke(&line, vertical_stroke);
                }
            }

            renderer.draw_geometry(frame.into_geometry());
        });
    }

    fn draw_layer(
        &self,
        renderer: &mut Renderer,
        state: &TilemapState,
        tilesets: &TilesetCollection,
        layer: &TilemapLayer,
        selected_map: bool,
        viewport: &Rectangle
    ) {
        match layer.layer_data {
            LayerData::TileLayer(ref tile_layer) => {
                let tile_size = Size::new(
                    tile_layer.get_tile_width() as f32,
                    tile_layer.get_tile_height() as f32
                );

                let mut frame = canvas::Frame::new(renderer, viewport.size());

                // draw low res tiles if zoomed out
                if self.editing_world {
                    for y in 0..tile_layer.rows {
                        for x in 0..tile_layer.cols {
                            let tile_rect = Rectangle::new(
                                Point::new(
                                    (x as f32) * tile_size.width,
                                    (y as f32) * tile_size.height
                                ),
                                tile_size
                            );

                            if !viewport.intersects(&tile_rect) {
                                continue;
                            }

                            // draw low-res tiles
                            if self.editing_world {
                                let tile_id = tile_layer.get_tile(x, y);
                                if tile_id == 0 {
                                    continue;
                                }

                                let color_result = tilesets.get_tile_average(tile_id);

                                if
                                    let Ok(possible_color) = color_result &&
                                    let Some(color) = possible_color
                                {
                                    frame.fill_rectangle(
                                        tile_rect.position(),
                                        tile_rect.size(),
                                        color
                                    );
                                }
                            }
                        }
                    }

                    renderer.draw_geometry(frame.into_geometry());
                    return;
                }

                let selected_layer =
                    selected_map &&
                    self.map_selection.selected_layer.unwrap_or_default() == layer.id;

                let tile_preview = if !selected_layer || self.tile_selection.selection_enabled {
                    vec![]
                } else {
                    if
                        let Some(brush) = &state.brush &&
                        let Some(mouse_x) = state.mouse_tile_x &&
                        let Some(mouse_y) = state.mouse_tile_y &&
                        mouse_x >= 0 &&
                        mouse_y >= 0
                    {
                        brush.preview(
                            tile_layer,
                            Point::new(mouse_x as usize, mouse_y as usize),
                            state.left_down,
                            &self.tile_selection
                        )
                    } else {
                        vec![]
                    }
                };

                for y in 0..tile_layer.rows {
                    for x in 0..tile_layer.cols {
                        let x_i32 = x as i32;
                        let y_i32 = y as i32;

                        let tile_rect = Rectangle::new(
                            Point::new((x as f32) * tile_size.width, (y as f32) * tile_size.height),
                            tile_size
                        );

                        if !viewport.intersects(&tile_rect) {
                            continue;
                        }

                        let mut tile_id = None;

                        if selected_layer && state.over_map {
                            if self.tile_selection.selection_enabled {
                                if
                                    let Some(start_x) = self.tile_selection.selection_start_x &&
                                    x >= start_x &&
                                    let Some(start_y) = self.tile_selection.selection_start_y &&
                                    y >= start_y &&
                                    let Some(width) = self.tile_selection.selection_width &&
                                    x < start_x + width &&
                                    let Some(height) = self.tile_selection.selection_height &&
                                    y < start_y + height
                                {
                                    let x1 = x - start_x;
                                    let y1 = y - start_y;

                                    for tile in &self.tile_selection.selected_tiles {
                                        if x1 == tile.x && y1 == tile.y {
                                            tile_id = Some(tile.tile_id);
                                            break;
                                        }
                                    }
                                }
                            } else if
                                !state.right_down &&
                                let Some(mouse_x) = state.mouse_tile_x &&
                                let Some(mouse_y) = state.mouse_tile_y &&
                                x_i32 >= mouse_x &&
                                y_i32 >= mouse_y &&
                                Self::is_in_selection(x, y, &self.tile_selection)
                            {
                                let x1 = x_i32 - mouse_x;
                                let y1 = y_i32 - mouse_y;

                                for tile in &tile_preview {
                                    if x1 == (tile.x as i32) && y1 == (tile.y as i32) {
                                        tile_id = Some(tile.tile_id);
                                        break;
                                    }
                                }
                            }
                        }

                        if tile_id == None {
                            tile_id = Some(tile_layer.get_tile(x, y));
                        }

                        tilesets.draw_tile(
                            &mut frame,
                            tile_id.unwrap(),
                            tile_rect.position().as_vector(),
                            viewport
                        );
                    }
                }

                renderer.draw_geometry(frame.into_geometry());
            }
            _ => {}
        }
    }

    fn draw_map_placement(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        world: &TilemapWorld,
        cursor_pos: Point,
        viewport: &Rectangle
    ) {
        let tile_size = Size::new(
            globals::DEFAULT_TILE_WIDTH as f32,
            globals::DEFAULT_TILE_HEIGHT as f32
        );

        let map_size = Size::new(
            globals::DEFAULT_MAP_WIDTH as f32,
            globals::DEFAULT_MAP_HEIGHT as f32
        );

        // TODO: Make this snap to nearby maps
        let map_pos = Vector::new(
            ((cursor_pos.x - map_size.width * 0.5) / tile_size.width).floor() * tile_size.width,
            ((cursor_pos.y - map_size.height * 0.5) / tile_size.height).floor() * tile_size.height
        );

        let map_rect = Rectangle::new(
            map_pos.as_point(),
            Size::new(map_size.width, map_size.height)
        );

        renderer.with_layer(*viewport, |renderer| {
            renderer.with_translation(map_pos, |renderer| {
                let mut frame = renderer.new_frame(*viewport - map_pos);

                let rect = geometry::Path::rectangle(Point::ORIGIN, map_rect.size());

                let border_stroke = geometry::Stroke
                    ::default()
                    .with_color((self.style.placement_border_color)(theme))
                    .with_width(self.style.placement_border_width);

                frame.fill(&rect, (self.style.placement_background_color)(theme));
                frame.stroke(&rect, border_stroke);

                renderer.draw_geometry(frame.into_geometry());
            });
        });

        // draw overlap
        renderer.with_layer(*viewport, |renderer| {
            let mut frame = renderer.new_frame(*viewport);

            let map_rects = world.get_map_rects(None);

            let overlap = map_rect.get_overlaps(map_rects);

            let overlap_stroke = geometry::Stroke
                ::default()
                .with_color((self.style.overlap_border_color)(theme))
                .with_width(self.style.overlap_border_width);
            let overlap_fill = (self.style.overlap_color)(theme);

            for rect in overlap {
                let path = geometry::Path::rectangle(rect.position(), rect.size());

                frame.stroke(&path, overlap_stroke);
                frame.fill(&path, overlap_fill);
            }

            renderer.draw_geometry(frame.into_geometry());
        });
    }

    pub fn is_in_selection(x: usize, y: usize, selection: &TileSelection) -> bool {
        if
            let Some(start_x) = selection.selection_start_x &&
            let Some(start_y) = selection.selection_start_y &&
            let Some(width) = selection.selection_width &&
            let Some(height) = selection.selection_height
        {
            return x >= start_x && y >= start_y && x < start_x + width && y < start_y + height;
        }

        return true;
    }

    fn is_over_selected(&self, cursor_pos: Point) -> ResizeDrag {
        let world = self.world.borrow();

        if let Some(selected_map_id) = self.map_selection.selected_map {
            let map = world.get_map(selected_map_id).unwrap();

            let map_x = map.x as f32;
            let map_y = map.y as f32;
            let map_width = map.width as f32;
            let map_height = map.height as f32;

            const RESIZE_OFFSET: f32 = globals::RESIZE_NODE_OFFSET + globals::RESIZE_NODE_RADIUS;
            const RESIZE_RADIUS_SQUARED: f32 =
                globals::RESIZE_NODE_RADIUS * globals::RESIZE_NODE_RADIUS;

            // Top
            if
                Point::new(map_x - RESIZE_OFFSET, map_y - RESIZE_OFFSET).distance_squared(
                    &cursor_pos
                ) <= RESIZE_RADIUS_SQUARED
            {
                return ResizeDrag::TopLeft;
            }

            if
                Point::new(map_x + map_width * 0.5, map_y - RESIZE_OFFSET).distance_squared(
                    &cursor_pos
                ) <= RESIZE_RADIUS_SQUARED
            {
                return ResizeDrag::Top;
            }

            if
                Point::new(
                    map_x + map_width + RESIZE_OFFSET,
                    map_y - RESIZE_OFFSET
                ).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED
            {
                return ResizeDrag::TopRight;
            }

            // Middle
            if
                Point::new(map_x - RESIZE_OFFSET, map_y + map_height * 0.5).distance_squared(
                    &cursor_pos
                ) <= RESIZE_RADIUS_SQUARED
            {
                return ResizeDrag::Left;
            }

            if
                Point::new(
                    map_x + map_width + RESIZE_OFFSET,
                    map_y + map_height * 0.5
                ).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED
            {
                return ResizeDrag::Right;
            }

            // Bottom
            if
                Point::new(
                    map_x - RESIZE_OFFSET,
                    map_y + map_height + RESIZE_OFFSET
                ).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED
            {
                return ResizeDrag::BottomLeft;
            }

            if
                Point::new(
                    map_x + map_width * 0.5,
                    map_y + map_height + RESIZE_OFFSET
                ).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED
            {
                return ResizeDrag::Bottom;
            }

            if
                Point::new(
                    map_x + map_width + RESIZE_OFFSET,
                    map_y + map_height + RESIZE_OFFSET
                ).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED
            {
                return ResizeDrag::BottomRight;
            }

            // Center
            if
                cursor_pos.x >= map_x &&
                cursor_pos.x < map_x + map_width &&
                cursor_pos.y >= map_y &&
                cursor_pos.y < map_y + map_height
            {
                return ResizeDrag::Center;
            }
        }

        ResizeDrag::None
    }

    fn get_drag_rect(
        drag_resize: ResizeDrag,
        pressed_x: f32,
        pressed_y: f32,
        mouse_x: f32,
        mouse_y: f32,
        tile_width: Option<f32>,
        tile_height: Option<f32>,
        map_size: Size
    ) -> Rectangle {
        // TODO: Make this snap to nearby maps
        let left = match drag_resize {
            | ResizeDrag::None
            | ResizeDrag::Top
            | ResizeDrag::Bottom
            | ResizeDrag::BottomRight
            | ResizeDrag::TopRight
            | ResizeDrag::Right => 0.0,
            ResizeDrag::Center => {
                if let Some(width) = tile_width {
                    let diff = mouse_x - pressed_x;

                    diff - (diff % width)
                } else {
                    mouse_x - pressed_x
                }
            }

            ResizeDrag::Left | ResizeDrag::TopLeft | ResizeDrag::BottomLeft => {
                let x = (mouse_x + globals::RESIZE_NODE_OFFSET).ceil();

                if let Some(width) = tile_width {
                    if x >= 0.0 {
                        (x - (x % width) + width).min(map_size.width - (map_size.width % width) - width)
                    } else {
                        (x - (x % width)).min(map_size.width - (map_size.width % width))
                    }
                } else {
                    x.min(map_size.width)
                }
            }
        };

        let top = match drag_resize {
            | ResizeDrag::None
            | ResizeDrag::Left
            | ResizeDrag::Right
            | ResizeDrag::Bottom
            | ResizeDrag::BottomLeft
            | ResizeDrag::BottomRight => 0.0,

            ResizeDrag::Center => {
                if let Some(height) = tile_height {
                    let diff = mouse_y - pressed_y;

                    diff - (diff % height)
                } else {
                    mouse_y - pressed_y
                }
            }

            ResizeDrag::Top | ResizeDrag::TopLeft | ResizeDrag::TopRight => {
                let y = (mouse_y + globals::RESIZE_NODE_OFFSET).ceil();

                if let Some(height) = tile_height {
                    if y >= 0.0 {
                    (   y - (y % height) + height).min(map_size.height - (map_size.height % height) - height)
                    } else {
                        (y - (y % height)).min(map_size.height - (map_size.height % height))
                    }
                } else {
                    y.min(map_size.height)
                }
            }
        };

        let width = match drag_resize {
            ResizeDrag::None | ResizeDrag::Top | ResizeDrag::Bottom | ResizeDrag::Center =>
                map_size.width,

            ResizeDrag::Left | ResizeDrag::TopLeft | ResizeDrag::BottomLeft => {
                let x = (mouse_x + globals::RESIZE_NODE_OFFSET).ceil();

                if let Some(width) = tile_width {
                    if x >= 0.0 {
                        (map_size.width - x + (x % width) - width).max(width)
                    } else {
                        (map_size.width - x + (x % width)).max(width)
                    }
                } else {
                    (map_size.width - x).max(1.0)
                }
            }

            ResizeDrag::Right | ResizeDrag::TopRight | ResizeDrag::BottomRight => {
                let x = (mouse_x - globals::RESIZE_NODE_OFFSET).floor();

                if let Some(width) = tile_width {
                    (x  - (x % width)).max(width)
                } else {
                    x.max(1.0)
                }
            }
        };

        let height = match drag_resize {
            ResizeDrag::None | ResizeDrag::Left | ResizeDrag::Right | ResizeDrag::Center =>
                map_size.height,

            ResizeDrag::Top | ResizeDrag::TopLeft | ResizeDrag::TopRight => {
                let y = (mouse_y + globals::RESIZE_NODE_OFFSET).ceil();

                if let Some(height) = tile_height {
                    if y >= 0.0 {
                        (map_size.height - y + (y % height) - height).max(height)
                    } else {
                        (map_size.height - y + (y % height)).max(height)
                    }
                } else {
                    (map_size.height - y).max(1.0)
                }
            }

            ResizeDrag::Bottom | ResizeDrag::BottomLeft | ResizeDrag::BottomRight => {
                let y = (mouse_y - globals::RESIZE_NODE_OFFSET).floor();

                if let Some(height) = tile_height {
                    (y - (y % height)).max(height)
                } else {
                    y.max(1.0)
                }
            }
        };

        Rectangle::new(Point::new(left, top), Size::new(width, height))
    }

    fn update_cursor_pos(
        &mut self,
        state: &mut TilemapState,
        shell: &mut iced::advanced::Shell<'_, Message>,
        pos: Point,
        map: &mut Tilemap,
        map_offset: Option<Vector>
    ) {
        if
            let Some(selected_layer_id) = self.map_selection.selected_layer &&
            let Some(layer) = map.get_layer(selected_layer_id).unwrap().tile_layer()
        {
            let tile_width = layer.get_tile_width();
            let tile_height = layer.get_tile_height();

            if tile_width == 0 || tile_height == 0 {
                state.over_map = false;
                state.mouse_tile_x = None;
                state.mouse_tile_y = None;
                state.pressed_tile_x = None;
                state.pressed_tile_y = None;
                return;
            }

            let position_unscaled =
                pos - Vector::new(map.x as f32, map.y as f32) - map_offset.unwrap_or_default();
            let position_unrounded = Point::new(
                position_unscaled.x / (tile_width as f32),
                position_unscaled.y / (tile_height as f32)
            );

            let position = Vector::new(
                position_unrounded.x.floor() as i32,
                position_unrounded.y.floor() as i32
            );

            if
                let Some(previous_x) = state.mouse_tile_x &&
                let Some(previous_y) = state.mouse_tile_y &&
                position.x == previous_x &&
                position.y == previous_y
            {
                return;
            }

            if
                position.x < 0 ||
                position.y < 0 ||
                position.x >= (layer.cols as i32) ||
                position.y >= (layer.rows as i32)
            {
                state.over_map = false;
            } else {
                state.over_map = true;
            }

            if state.dragging_map == ResizeDrag::None && state.over_map && !self.editing_world {
                if
                    state.dragging_selection &&
                    state.left_down &&
                    let Some(previous_mouse_x) = state.mouse_tile_x &&
                    let Some(previous_mouse_y) = state.mouse_tile_y &&
                    previous_mouse_x >= 0 &&
                    previous_mouse_y >= 0 &&
                    Self::is_in_selection(
                        previous_mouse_x as usize,
                        previous_mouse_y as usize,
                        &self.tile_selection
                    )
                {
                    let dx = (position.x as i32) - (previous_mouse_x as i32);
                    let dy = (position.y as i32) - (previous_mouse_y as i32);

                    shell.publish(Message::Tilemap(MoveSelection(dx, dy)));
                }

                if !self.tile_selection.selection_enabled {
                    if self.tile_selection.random_enabled {
                        shell.publish(Message::Tileset(TilesetEvent::RandomizeSelection));
                    }

                    if state.left_down {
                        self.update_brush_state_map(
                            map,
                            Point::new(position.x as usize, position.y as usize),
                            state,
                            |brush, layer, mouse_pos, selection| {
                                if brush.get_can_drag() {
                                    brush.draw(layer, mouse_pos, selection);
                                }
                            }
                        );
                    } else if state.right_down {
                        shell.publish(
                            Message::Tilemap(
                                TilemapEvent::EraseTile(position.x as usize, position.y as usize)
                            )
                        );
                    }
                }
            }

            state.mouse_tile_x = Some(position.x);
            state.mouse_tile_y = Some(position.y);

            shell.request_redraw();
        }
    }

    fn update_brush_state<P>(&self, state: &mut TilemapState, func: P)
        where P: FnOnce(&mut Box<dyn TileBrush>, &mut TileLayer, Point<usize>, &TileSelection)
    {
        if
            let Some(mouse_x) = state.mouse_tile_x &&
            let Some(mouse_y) = state.mouse_tile_y &&
            mouse_x >= 0 &&
            mouse_y >= 0 &&
            let Some(selected_map_id) = self.map_selection.selected_map
        {
            let mouse_pos = Point::new(mouse_x as usize, mouse_y as usize);

            let world = self.world.clone();
            let mut world = world.borrow_mut();
            let map = world.get_map_mut(selected_map_id).unwrap();

            self.update_brush_state_map(map, mouse_pos, state, func);
        }
    }

    fn update_brush_state_map<P>(
        &self,
        map: &mut Tilemap,
        mouse_pos: Point<usize>,
        state: &mut TilemapState,
        func: P
    )
        where P: FnOnce(&mut Box<dyn TileBrush>, &mut TileLayer, Point<usize>, &TileSelection)
    {
        if
            let Some(brush) = &mut state.brush &&
            let Some(selected_layer_id) = self.map_selection.selected_layer
        {
            let layer = map.get_layer_mut(selected_layer_id).unwrap();

            if let Some(tile_layer) = layer.tile_layer_mut() {
                let cols = tile_layer.cols;
                let rows = tile_layer.rows;

                if mouse_pos.x >= cols || mouse_pos.y >= rows {
                    return;
                }

                func(brush, tile_layer, mouse_pos, &self.tile_selection);
            }
        }
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeDrag {
    #[default]
    None,

    TopLeft,
    Top,
    TopRight,

    Left,
    Center,
    Right,

    BottomLeft,
    Bottom,
    BottomRight,
}

#[derive(Default)]
pub struct TilemapState {
    pub left_down: bool,
    pub right_down: bool,

    pub mouse_tile_x: Option<i32>,
    pub mouse_tile_y: Option<i32>,
    pub pressed_tile_x: Option<i32>,
    pub pressed_tile_y: Option<i32>,

    pub pressed_x: Option<f32>,
    pub pressed_y: Option<f32>,

    pub brush: Option<Box<dyn TileBrush>>,

    dragging_selection: bool,
    dragging_map: ResizeDrag,
    over_map: bool,

    placing_map: bool,
}

impl TilemapState {
    pub fn start_dragging(&mut self) {
        self.dragging_selection = true;
    }

    pub fn set_placing_map(&mut self, value: bool) {
        self.placing_map = value;
    }
}

#[derive(Debug, Clone, Default)]
pub struct MapSelectionState {
    pub selected_map: Option<ID>,
    pub selected_layer: Option<ID>,
}

pub struct TilemapStyle {
    background_line_color: Box<dyn Fn(&Theme) -> Color>,

    selection_color: Box<dyn Fn(&Theme) -> Color>,

    layer_background_color: Box<dyn Fn(&Theme) -> Color>,
    layer_gridline_color: Box<dyn Fn(&Theme) -> Color>,

    overlap_color: Box<dyn Fn(&Theme) -> Color>,
    overlap_border_color: Box<dyn Fn(&Theme) -> Color>,

    placement_border_color: Box<dyn Fn(&Theme) -> Color>,
    placement_background_color: Box<dyn Fn(&Theme) -> Color>,

    axis_line_width: f32,
    grid_line_width: f32,
    grid_line_length: f32,
    max_grid_lines: usize,

    layer_gridline_width: f32,

    drag_border_width: f32,

    overlap_border_width: f32,

    placement_border_width: f32,
}

impl std::fmt::Debug for TilemapStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TilemapStyle")
            .field("axis_line_width", &self.axis_line_width)
            .field("grid_line_width", &self.grid_line_width)
            .field("layer_gridline_width", &self.layer_gridline_width)
            .field("drag_border_width", &self.drag_border_width)
            .finish()
    }
}

impl Default for TilemapStyle {
    fn default() -> Self {
        Self {
            background_line_color: Box::new(
                |theme| theme.extended_palette().background.weakest.color
            ),

            selection_color: Box::new(|theme| theme.palette().primary),

            layer_background_color: Box::new(
                |theme| theme.extended_palette().background.weaker.color
            ),
            layer_gridline_color: Box::new(|theme| theme.extended_palette().background.weak.color),

            overlap_color: Box::new(|theme| theme.palette().warning.scale_alpha(0.3)),
            overlap_border_color: Box::new(|theme| theme.extended_palette().warning.strong.color),

            placement_border_color: Box::new(|theme| theme.extended_palette().primary.strong.color),
            placement_background_color: Box::new(|theme|
                theme.extended_palette().primary.weak.color.scale_alpha(0.3)
            ),

            axis_line_width: 2.0,
            grid_line_width: 0.5,
            grid_line_length: 4.0,
            max_grid_lines: 5000,

            layer_gridline_width: 0.75,

            drag_border_width: 3.0,

            overlap_border_width: 1.0,

            placement_border_width: 3.0,
        }
    }
}
