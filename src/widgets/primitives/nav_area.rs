use iced::{
    Element,
    Point,
    Theme,
    Transformation,
    Vector,
    advanced::{ Renderer, Widget, layout, widget::tree },
    widget::Id,
};

use crate::{
    Message,
    mouse_state::MouseState,
    utils::{ globals, math::clamp_f32, extensions::point::as_vector },
};

pub struct NavArea<'a, Message, Theme = crate::theme::Theme, Renderer = iced::Renderer>
    where Renderer: iced::advanced::Renderer {
    id: Option<Id>,
    min_offset: Option<Vector>,
    max_offset: Option<Vector>,
    add_offset: Option<Vector>,
    logical_offset: Option<Vector>,
    zoom_threshold: Option<f32>,
    on_threshold: Option<Box<dyn Fn(bool) -> Message>>,
    child: Element<'a, Message, Theme, Renderer>,
}

impl<'a, Message, Theme, Renderer> NavArea<'a, Message, Theme, Renderer>
    where Renderer: iced::advanced::Renderer
{
    pub fn new(child: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            id: None,
            min_offset: None,
            max_offset: None,
            add_offset: None,
            logical_offset: None,
            zoom_threshold: None,
            on_threshold: None,
            child: child.into(),
        }
    }

    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);

        self
    }

    pub fn min_offset(mut self, offset: Vector) -> Self {
        self.min_offset = Some(offset);

        self
    }

    pub fn max_offset(mut self, offset: Vector) -> Self {
        self.max_offset = Some(offset);

        self
    }

    pub fn additional_offset(mut self, offset: Vector) -> Self {
        self.add_offset = Some(offset);

        self
    }

    pub fn logical_offset(mut self, offset: Vector) -> Self {
        self.logical_offset = Some(offset);

        self
    }

    pub fn zoom_threshold(mut self, threshold: f32) -> Self {
        self.zoom_threshold = Some(threshold);

        self
    }

    pub fn on_threshold(mut self, on_threshold: impl (Fn(bool) -> Message) + 'static) -> Self {
        self.on_threshold = Some(Box::new(on_threshold));

        self
    }
}

pub fn nav_area<'a, Message, Theme, Renderer>(
    child: impl Into<Element<'a, Message, Theme, Renderer>>
) -> NavArea<'a, Message, Theme, Renderer>
    where Renderer: iced::advanced::Renderer
{
    NavArea::new(child)
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for NavArea<'a, Message, Theme, Renderer>
    where Renderer: iced::advanced::Renderer
{
    fn size(&self) -> iced::Size<iced::Length> {
        return iced::Size::new(iced::Length::Fill, iced::Length::Fill);
    }

    fn tag(&self) -> tree::Tag {
        struct Marker;
        tree::Tag::of::<Marker>()
    }

    fn state(&self) -> iced::advanced::widget::tree::State {
        tree::State::new(NavState {
            min_offset: self.min_offset,
            max_offset: self.max_offset,
            ..Default::default()
        })
    }

    fn layout(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        renderer: &Renderer,
        limits: &iced::advanced::layout::Limits
    ) -> iced::advanced::layout::Node {
        let node = self.child.as_widget_mut().layout(tree, renderer, limits);

        layout::Node::with_children(limits.max(), vec![node])
    }

    fn draw(
        &self,
        tree: &iced::advanced::widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        viewport: &iced::Rectangle
    ) {
        let state = tree.state.downcast_ref::<NavState>();

        let offset = self.add_offset.unwrap_or_default() + viewport.position().as_vector();

        let base_translation = Transformation::translate(offset.x, offset.y);

        let transformation =
            base_translation *
            Transformation::scale(state.zoom) *
            Transformation::translate(state.offset.x, state.offset.y);

        let inverse = transformation.inverse();

        let child_bounds = layout.children().next().unwrap().bounds();
        let child_pos = Point::new(child_bounds.x / state.zoom, child_bounds.y / state.zoom);

        let child_node = layout::Node::new(child_bounds.size()).move_to(child_pos);
        let child_layout = layout::Layout::new(&child_node);

        renderer.with_layer(*viewport, |renderer| {
            renderer.with_transformation(transformation, |renderer| {
                self.child
                    .as_widget()
                    .draw(
                        &tree.children[0],
                        renderer,
                        theme,
                        style,
                        child_layout,
                        cursor * inverse,
                        &(*viewport * inverse)
                    );
            });
        });
    }

    fn update(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        event: &iced::Event,
        layout: layout::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>,
        viewport: &iced::Rectangle
    ) {
        let bounds = layout.bounds();

        let state = tree.state.downcast_mut::<NavState>();

        let transformation = self.get_transformation(bounds.position(), &state);
        let inverse = transformation.inverse();

        let bounds =
            bounds +
            self.add_offset.unwrap_or_default() +
            self.logical_offset.unwrap_or_default() +
            viewport.position().as_vector();

        match event {
            iced::Event::Mouse(mouse_event) => {
                match mouse_event {
                    iced::mouse::Event::ButtonPressed(button) => {
                        if state.mouse.pos.is_none() {
                            return;
                        }

                        match button {
                            iced::mouse::Button::Left => {
                                state.mouse.left_down = true;
                            }
                            iced::mouse::Button::Right => {
                                state.mouse.right_down = true;
                            }
                            iced::mouse::Button::Middle => {
                                state.mouse.middle_down = true;
                            }
                            _ => {}
                        }
                    }
                    iced::mouse::Event::ButtonReleased(button) => {
                        match button {
                            iced::mouse::Button::Left => {
                                state.mouse.left_down = false;
                            }
                            iced::mouse::Button::Right => {
                                state.mouse.right_down = false;
                            }
                            iced::mouse::Button::Middle => {
                                state.mouse.middle_down = false;
                            }
                            _ => {}
                        }
                    }
                    iced::mouse::Event::WheelScrolled { delta } => {
                        if let iced::mouse::ScrollDelta::Lines { x: _, y } = delta {
                            if *y == 0.0 || state.mouse.pos.is_none() {
                                return;
                            }

                            let mouse_pos = state.mouse.pos.unwrap();

                            let old_scale = state.zoom;

                            let scale_delta = 1.0 / (1.0 + y * -globals::SCROLL_SPEED);
                            state.zoom = clamp_f32(
                                globals::MIN_ZOOM,
                                globals::MAX_ZOOM,
                                scale_delta * state.zoom
                            );

                            let zoom_scale_inverse = 1.0 / state.zoom;

                            let offset_scale = (old_scale - state.zoom) * zoom_scale_inverse;
                            state.offset += mouse_pos * offset_scale;
                            state.clamp_offset();

                            if let Some(cursor_pos) = cursor.position_in(*viewport) {
                                // Note: this may cause unintended behavior when world_offset gets clamped
                                let unscaled_mouse_pos =
                                    cursor_pos - Vector::new(bounds.x, bounds.y);

                                state.mouse.pos = Some(
                                    Vector::new(unscaled_mouse_pos.x, unscaled_mouse_pos.y) *
                                        zoom_scale_inverse
                                );
                            } else {
                                state.mouse.pos = None;
                            }

                            if
                                let Some(threshold) = self.zoom_threshold &&
                                let Some(on_threshold) = &self.on_threshold
                            {
                                if !state.over_threshold && state.zoom > threshold {
                                    state.over_threshold = true;

                                    shell.publish(on_threshold(true));
                                } else if state.over_threshold && state.zoom < threshold {
                                    state.over_threshold = false;

                                    shell.publish(on_threshold(false));
                                }
                            }

                            shell.request_redraw();
                        }
                    }
                    iced::mouse::Event::CursorMoved { position } => {
                        if
                            position.x < bounds.x ||
                            position.y < bounds.y ||
                            position.x >= bounds.x + bounds.width ||
                            position.y >= bounds.y + bounds.height
                        {
                            if state.mouse.pos.is_some() {
                                let event = iced::Event::Mouse(iced::mouse::Event::CursorLeft);

                                self.child
                                    .as_widget_mut()
                                    .update(
                                        &mut tree.children[0],
                                        &event,
                                        layout.child(0),
                                        cursor,
                                        renderer,
                                        clipboard,
                                        shell,
                                        viewport
                                    );
                            }

                            state.mouse.pos = None;
                            return;
                        }

                        let new_pos =
                            (position.as_vector() - bounds.position().as_vector()) / state.zoom;

                        if
                            let Some(previous_pos) = state.mouse.pos &&
                            ((state.left_drag_enabled && state.mouse.left_down) ||
                                state.mouse.middle_down)
                        {
                            let delta = new_pos - previous_pos;

                            state.offset += delta;
                            state.clamp_offset();
                            shell.request_redraw();
                        }

                        // mouse is re-entering the bounds
                        if state.mouse.pos.is_none() {
                            let event = iced::Event::Mouse(iced::mouse::Event::CursorEntered);

                            self.child
                                .as_widget_mut()
                                .update(
                                    &mut tree.children[0],
                                    &event,
                                    layout.child(0),
                                    cursor,
                                    renderer,
                                    clipboard,
                                    shell,
                                    viewport
                                );
                        }

                        state.mouse.pos = Some(new_pos);

                        // run the child even with the adjusted position
                        let event = iced::Event::Mouse(iced::mouse::Event::CursorMoved {
                            position: Point::new(
                                new_pos.x - state.offset.x,
                                new_pos.y - state.offset.y
                            ),
                        });

                        self.child
                            .as_widget_mut()
                            .update(
                                &mut tree.children[0],
                                &event,
                                layout.child(0),
                                cursor * inverse,
                                renderer,
                                clipboard,
                                shell,
                                &(*viewport * inverse)
                            );
                        return;
                    }
                    iced::mouse::Event::CursorLeft => {
                        state.mouse.pos = None;
                    }
                    _ => {}
                }
            }
            _ => {}
        }

        if state.mouse.pos == None {
            return; // if the mouse isn't inside the borders, don't pass it on
        }

        self.child
            .as_widget_mut()
            .update(
                &mut tree.children[0],
                event,
                layout.child(0),
                cursor * inverse,
                renderer,
                clipboard,
                shell,
                &(*viewport * inverse)
            );
    }

    fn children(&self) -> Vec<iced::advanced::widget::Tree> {
        vec![iced::advanced::widget::Tree::new(self.child.as_widget())]
    }

    fn diff(&self, tree: &mut iced::advanced::widget::Tree) {
        tree.diff_children(std::slice::from_ref(&self.child))
    }

    fn mouse_interaction(
        &self,
        tree: &tree::Tree,
        layout: layout::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        viewport: &iced::Rectangle,
        renderer: &Renderer
    ) -> iced::advanced::mouse::Interaction {
        let bounds = layout.bounds();

        let state = tree.state.downcast_ref::<NavState>();
        let transformation = self.get_transformation(bounds.position(), &state);
        let inverse = transformation.inverse();

        self.child
            .as_widget()
            .mouse_interaction(
                &tree.children[0],
                layout.child(0),
                cursor * inverse,
                &(*viewport * inverse),
                renderer
            )
    }

    fn operate(
        &mut self,
        tree: &mut tree::Tree,
        layout: layout::Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced::advanced::widget::Operation
    ) {
        operation.container(None, layout.bounds());

        operation.traverse(
            &mut (|operation| {
                self.child
                    .as_widget_mut()
                    .operate(&mut tree.children[0], layout.child(0), renderer, operation);
            })
        );
    }
}

impl<'a, Message, Theme, Renderer> NavArea<'a, Message, Theme, Renderer>
    where Renderer: iced::advanced::Renderer
{
    pub fn get_transformation(&self, offset: Point, state: &NavState) -> Transformation {
        let offset =
            offset + self.add_offset.unwrap_or_default() + self.logical_offset.unwrap_or_default();

        Transformation::translate(offset.x, offset.y) *
            Transformation::scale(state.zoom) *
            Transformation::translate(state.offset.x, state.offset.y)
    }
}

impl<'a, Message: 'a, Theme: 'a, Renderer> From<NavArea<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
    where Renderer: iced::advanced::Renderer + 'a
{
    fn from(value: NavArea<'a, Message, Theme, Renderer>) -> Self {
        Element::new(value)
    }
}

pub struct NavState {
    zoom: f32,
    over_threshold: bool,
    offset: Vector,
    min_offset: Option<Vector>,
    max_offset: Option<Vector>,
    mouse: MouseState,
    left_drag_enabled: bool, // even if this is false, middle click will still be able to drag
}

impl Default for NavState {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            over_threshold: false,
            offset: Default::default(),
            min_offset: Default::default(),
            max_offset: Default::default(),
            mouse: Default::default(),
            left_drag_enabled: Default::default(),
        }
    }
}

impl NavState {
    fn clamp_offset(&mut self) {
        if let Some(min_offset) = self.min_offset {
            if self.offset.x < min_offset.x {
                self.offset.x = min_offset.x;
            }

            if self.offset.y < min_offset.y {
                self.offset.y = min_offset.y;
            }
        }

        if let Some(max_offset) = self.max_offset {
            if self.offset.x > max_offset.x {
                self.offset.x = max_offset.x;
            }

            if self.offset.y > max_offset.y {
                self.offset.y = max_offset.y;
            }
        }
    }
}
