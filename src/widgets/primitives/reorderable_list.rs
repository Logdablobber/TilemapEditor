use std::fmt::Display;

use iced::{
    Color, Element, Length, Point, Rectangle, Renderer, Size, Vector, advanced::{
        Layout,
        Overlay,
        Renderer as _,
        Widget,
        graphics::geometry::{ self, Renderer as _, frame::Backend as _ },
        layout,
        overlay,
        widget,
    }, widget::Id,
};

use crate::{ Message, theme::Theme, utils::{extensions::vector::as_point, globals, math::clamp_f32} };

pub struct ReorderableList<'a, T> where T: Display + 'static {
    id: Id,
    items: &'a Vec<T>,
    selected_index: usize,
    on_selected: Option<Box<dyn Fn(usize) -> Message>>,
    item_height: f32,
    drag_area_width: f32,
}

impl<'a, T> ReorderableList<'a, T> where T: Display + 'static {
    pub fn new(
        items: &'a Vec<T>,
        drag_area_width: f32,
        item_height: f32,
        id: Id
    ) -> ReorderableList<'a, T> {
        ReorderableList {
            id: id,
            items: items,
            selected_index: Default::default(),
            on_selected: None,
            item_height: item_height,
            drag_area_width: drag_area_width,
        }
    }

    pub fn selected_index(mut self, index: usize) -> Self {
        self.selected_index = index;

        self
    }

    pub fn on_selected(mut self, message: impl (Fn(usize) -> Message) + 'static) -> Self {
        self.on_selected = Some(Box::new(message));

        self
    }

    fn move_item(&mut self, state: &mut ReorderableListState, from: usize, to: usize) {
        for i in 0..state.order.len() {
            let item = state.order[i];

            if item == from {
                state.order[i] = to;
                continue;
            }

            if (item > from && item > to) || (item < from && item < to) {
                continue;
            }

            if item > from && item <= to {
                state.order[i] -= 1;
                continue;
            }

            state.order[i] += 1;
        }
    }
}

impl<T> Widget<Message, Theme, Renderer> for ReorderableList<'_, T> where T: Display {
    fn size(&self) -> iced::Size<iced::Length> {
        return iced::Size::new(iced::Length::Fill, iced::Length::Fill);
    }

    fn state(&self) -> widget::tree::State {
        let mut order = Vec::with_capacity(self.items.len());

        for i in 0..self.items.len() {
            order.push(i);
        }

        widget::tree::State::new(ReorderableListState {
            order: order,
            ..Default::default()
        })
    }

    fn tag(&self) -> widget::tree::Tag {
        struct Marker;

        widget::tree::Tag::of::<Marker>()
    }

    fn layout(
        &mut self,
        _tree: &mut iced::advanced::widget::Tree,
        _renderer: &Renderer,
        limits: &iced::advanced::layout::Limits
    ) -> iced::advanced::layout::Node {
        let item_count = self.items.len() as f32;

        layout::atomic(limits, Length::Fill, Length::Fixed(self.item_height * item_count))
    }

    fn draw(
        &self,
        tree: &iced::advanced::widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        _cursor: iced::advanced::mouse::Cursor,
        viewport: &iced::Rectangle
    ) {
        let state = tree.state.downcast_ref::<ReorderableListState>();

        let bounds = layout.bounds();

        renderer.with_layer(*viewport, |renderer| {
            for i in 0..self.items.len() {
                let y = (state.order[i] as f32) * self.item_height;
                let offset = Vector::new(bounds.x, bounds.y + y);

                if offset.y >= viewport.y + viewport.height {
                    return;
                } else if offset.y + self.item_height < viewport.y {
                    continue;
                }

                renderer.with_translation(offset, |renderer| {
                    let item_bounds = Rectangle::new(
                        Point::ORIGIN,
                        Size::new(bounds.width, self.item_height)
                    );

                    let mut frame = renderer.new_frame(item_bounds);

					// TODO: Re-theme this
					// * For Win95, this should be a dark blue box around selected text
					// * And White text
                    let background = if self.selected_index == i {
                        theme.background
                    } else {
                        Color::TRANSPARENT
                    };

                    if state.grabbed_index.is_some_and(|value| value == i) {
                        frame.fill_rectangle(
                            item_bounds.position(),
                            Size::new(item_bounds.width, item_bounds.height),
                            background.scale_alpha(0.5)
                        );

                        renderer.draw_geometry(frame.into_geometry());
                        return;
                    }

                    frame.fill_rectangle(
                        item_bounds.position(),
                        Size::new(item_bounds.width, item_bounds.height),
                        background
                    );

                    renderer.draw_geometry(frame.into_geometry());

                    let mut child_bounds = Rectangle::new(
                        Point::ORIGIN,
                        Size::new(item_bounds.width - self.drag_area_width, item_bounds.height)
                    );

                    if offset.y + child_bounds.height > viewport.y + viewport.height {
                        child_bounds.height = viewport.y + viewport.height - offset.y;
                    } else if offset.y < viewport.y {
                        let offset = viewport.y - offset.y;
                        child_bounds.height -= offset;
                        child_bounds.y += offset;
                    }

                    let x_offset = Vector::new(self.drag_area_width, 0.0);

                    renderer.with_layer(child_bounds + x_offset, |renderer| {
                        renderer.with_translation(x_offset, |renderer| {
                            let mut frame = renderer.new_frame(child_bounds);

							let mut text = geometry::Text::from(self.items[i].to_string());
							text.font = globals::FONT;

                            frame.fill_text(text);

                            renderer.draw_geometry(frame.into_geometry());
                        });
                    });
                });
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        event: &iced::Event,
        layout: layout::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>,
        _viewport: &iced::Rectangle
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<ReorderableListState>();

        let cursor_pos = cursor.position_in(bounds);

        if let Some(cursor_pos) = cursor_pos {
            match event {
                iced::event::Event::Mouse(mouse_event) => {
                    match mouse_event {
                        iced::mouse::Event::ButtonPressed(button) => {
                            if
                                *button == iced::mouse::Button::Left &&
                                cursor_pos.x >= 0.0 &&
                                cursor_pos.y >= 0.0 &&
                                cursor_pos.y < bounds.height
                            {
                                if
                                    cursor_pos.x < self.drag_area_width &&
                                    state.grabbed_index.is_none()
                                {
                                    let index = (cursor_pos.y / self.item_height) as usize;

                                    state.grabbed_index = state.order
                                        .iter()
                                        .position(|item| *item == index);
                                    state.mouse_offset = Vector::new(
                                        cursor_pos.x,
                                        cursor_pos.y - (index as f32) * self.item_height
                                    );

                                    shell.request_redraw();
                                } else if let Some(on_selected) = &self.on_selected {
                                    let index = (cursor_pos.y / self.item_height) as usize;
                                    let base_index = state.order
                                        .iter()
                                        .position(|item| *item == index)
                                        .unwrap();

                                    shell.publish(on_selected(base_index));
                                    shell.request_redraw();
                                }
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut widget::Tree,
        layout: Layout<'a>,
        _renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<ReorderableListState>();

        if state.grabbed_index.is_some() {
            return Some(
                overlay::Element::new(
                    Box::new(ReorderableListOverlay {
                        list: self,
                        state: tree,
                        layout: layout,
                        viewport: *viewport,
                        translation: translation + Vector::new(0.0, viewport.y),
                    })
                )
            );
        }

        None
    }

    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn widget::Operation
    ) {
        let state = tree.state.downcast_mut::<ReorderableListState>();
        operation.custom(Some(&self.id), layout.bounds(), state);
        operation.container(Some(&self.id), layout.bounds());
    }
}

impl<'a, T> From<ReorderableList<'a, T>>
    for Element<'a, Message, Theme, Renderer>
    where T: Display + 'static
{
    fn from(value: ReorderableList<'a, T>) -> Self {
        Element::new(value)
    }
}

struct ReorderableListOverlay<'a, 'b, T> where T: Display + 'static {
    list: &'a mut ReorderableList<'b, T>,
    state: &'a mut iced::advanced::widget::Tree,
    layout: Layout<'a>,
    viewport: Rectangle,
    translation: Vector,
}

impl<T> Overlay<Message, Theme, Renderer>
    for ReorderableListOverlay<'_, '_, T>
    where T: Display + 'static
{
    fn layout(&mut self, _renderer: &Renderer, _bounds: Size) -> layout::Node {
        layout::Node::new(Size::new(self.layout.bounds().width, self.list.item_height))
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &iced::advanced::renderer::Style,
        layout: Layout<'_>,
        cursor: iced::advanced::mouse::Cursor
    ) {
        let state = self.state.state.downcast_ref::<ReorderableListState>();

        // grabbed index cannot be null if this overlay exists
        let index = state.grabbed_index.unwrap();

        let bounds = layout.bounds();

        if let Some(cursor_pos) = cursor.position() {
            let y = clamp_f32(
                self.translation.y,
                self.list.item_height * ((self.list.items.len() - 1) as f32) + self.translation.y,
                cursor_pos.y -
                    state.mouse_offset.y
            );

            let translation = Vector::new(self.translation.x + self.layout.position().x, y);

            renderer.with_layer(Rectangle::new(self.translation.as_point(), self.viewport.size()), |renderer| {
                renderer.with_translation(translation, |renderer| {
                    let mut frame = renderer.new_frame(
                        Rectangle::new(Point::ORIGIN, bounds.size())
                    );

                    frame.fill_rectangle(Point::ORIGIN, bounds.size(), theme.background);

                    renderer.draw_geometry(frame.into_geometry());

                    let child_bounds = Rectangle::new(
                        Point::ORIGIN,
                        Size::new(bounds.width - self.list.drag_area_width, bounds.height)
                    );

                    let child_offset = Vector::new(self.list.drag_area_width, 0.0);

                    renderer.with_layer(child_bounds + child_offset, |renderer| {
                        renderer.with_translation(child_offset, |renderer| {
                            let mut frame = renderer.new_frame(bounds);

							let mut text = geometry::Text::from(self.list.items[index].to_string());
							text.font = globals::FONT;

                            frame.fill_text(
                                text
                            );

                            renderer.draw_geometry(frame.into_geometry());
                        });
                    });
                });
            });
        }
    }

    fn update(
        &mut self,
        event: &iced::Event,
        _layout: Layout<'_>,
        _cursor: iced::advanced::mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>
    ) {
        match event {
            iced::event::Event::Mouse(mouse_event) => {
                match mouse_event {
                    iced::mouse::Event::ButtonReleased(button) => {
                        match button {
                            iced::mouse::Button::Left => {
                                let state = self.state.state.downcast_mut::<ReorderableListState>();

                                state.grabbed_index = None;
                                shell.request_redraw();
                            }
                            _ => {}
                        }
                    }
                    iced::mouse::Event::CursorMoved { position } => {
                        let state = self.state.state.downcast_mut::<ReorderableListState>();

                        if let Some(grabbed_index) = state.grabbed_index {
                            let mouse_y =
                                position.y -
                                state.mouse_offset.y -
                                self.translation.y -
                                self.viewport.y +
                                self.layout.position().y;

                            let index = clamp_f32(
                                0.0,
                                (self.list.items.len() - 1) as f32,
                                mouse_y / self.list.item_height
                            ) as usize;

                            let order = state.order[grabbed_index];

                            if index != order {
                                self.list.move_item(state, order, index);
                            }

                            shell.request_redraw();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

#[derive(Default)]
pub struct ReorderableListState {
    order: Vec<usize>,
    grabbed_index: Option<usize>,
    mouse_offset: Vector,
}

impl ReorderableListState {
    pub fn get_order(&self) -> Vec<usize> {
        self.order.clone()
    }

    pub fn add_item(&mut self) {
        self.order.push(self.order.len());
    }
}
