use iced::{
    Element,
    Event,
    Length,
    Padding,
    Rectangle,
    Vector,
    advanced::{
        Overlay,
        Widget,
        graphics::geometry::frame::Backend as _,
        layout::{ self, Limits },
        mouse,
        widget::tree,
    },
    widget::button,
};

use crate::utils::extensions::{ color::to_fill as _, point::as_vector };

pub struct Dropdown<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: button::Catalog {
    button: Element<'a, Message, Theme, Renderer>,
    width: Length,
    height: Length,
    padding: Padding,
    contents: Vec<Element<'a, Message, Theme, Renderer>>,
    from_top: bool,
    from_left: bool,
    class: Theme::Class<'a>,
    status: Option<button::Status>,
}

impl<'a, Message, Theme, Renderer> Dropdown<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: button::Catalog
{
    pub fn new(
        button: impl Into<Element<'a, Message, Theme, Renderer>>,
        // TODO: Potentially make this Item = impl Into<Element<'a, Message, Theme, Renderer>>
        contents: impl IntoIterator<Item = Element<'a, Message, Theme, Renderer>>
    ) -> Self {
        Self {
            button: button.into(),
            contents: contents.into_iter().collect(),
            width: Length::Shrink,
            height: Length::Shrink,
            padding: Padding::default(),
            from_left: true,
            from_top: true,
            class: Theme::default(),
            status: None,
        }
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();

        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();

        self
    }

    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();

        self
    }

    pub fn from_bottom(mut self) -> Self {
        self.from_top = false;

        self
    }

    pub fn from_right(mut self) -> Self {
        self.from_left = false;

        self
    }
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Dropdown<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: button::Catalog
{
    fn size(&self) -> iced::Size<iced::Length> {
        self.button.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        renderer: &Renderer,
        limits: &iced::advanced::layout::Limits
    ) -> iced::advanced::layout::Node {
        layout::padded(limits, self.width, self.height, self.padding, |limits| {
            let child_layout = self.button
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, limits);

            layout::Node::with_children(
                child_layout.size(),
                vec![layout::Node::new(child_layout.size())]
            )
        })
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
        self.button
            .as_widget()
            .draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
    }

    fn state(&self) -> tree::State {
        tree::State::new(DropdownState::default())
    }

    fn tag(&self) -> tree::Tag {
        struct Marker;

        tree::Tag::of::<Marker>()
    }

    fn children(&self) -> Vec<tree::Tree> {
        // Don't think about it too hard.
        [tree::Tree::new(self.button.as_widget())]
            .into_iter()
            .chain(
                self.contents
                    .iter()
                    .map(|item| tree::Tree::new(item.as_widget()))
                    .into_iter()
            )
            .collect()
    }

    fn diff(&self, tree: &mut tree::Tree) {
        tree.diff_children(
            [self.button.as_widget()]
                .into_iter()
                .chain(self.contents.iter().map(|item| item.as_widget()))
                .collect::<Vec<_>>()
                .as_slice()
        )
    }

    fn update(
        &mut self,
        tree: &mut tree::Tree,
        event: &iced::Event,
        layout: layout::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>,
        viewport: &Rectangle
    ) {
        let state = tree.state.downcast_mut::<DropdownState>();
        let bounds = layout.bounds();

        match event {
            iced::Event::Mouse(mouse_event) => {
                match mouse_event {
                    iced::mouse::Event::CursorMoved { position: _ } => {
                        if cursor.is_over(bounds) {
                            if
                                !matches!(
                                    self.status,
                                    Some(button::Status::Pressed) |
                                        Some(button::Status::Hovered) |
                                        Some(button::Status::Disabled)
                                )
                            {
                                self.status = Some(button::Status::Hovered);
                                shell.request_redraw();
                            }
                        } else if self.status == Some(button::Status::Hovered) {
                            self.status = Some(button::Status::Active);
                            shell.request_redraw();
                        }
                    }
                    iced::mouse::Event::ButtonPressed(button) => {
                        match button {
                            iced::mouse::Button::Left if
                                matches!(self.status, Some(button::Status::Hovered))
                            => {
                                self.status = Some(button::Status::Pressed);
                                shell.request_redraw();
                            }
                            _ => {}
                        }
                    }
                    iced::mouse::Event::ButtonReleased(button) => {
                        match button {
                            iced::mouse::Button::Left => {
                                if
                                    self.status == Some(button::Status::Pressed) &&
                                    cursor.is_over(bounds)
                                {
                                    self.status = Some(button::Status::Hovered);
                                    state.is_open = true;
                                    shell.request_redraw();
                                } else if state.is_open {
                                    self.status = None;
                                    state.is_open = false;
                                    shell.request_redraw();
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

        self.button
            .as_widget_mut()
            .update(
                &mut tree.children[0],
                event,
                layout.child(0),
                cursor,
                renderer,
                clipboard,
                shell,
                viewport
            );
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
                self.button
                    .as_widget_mut()
                    .operate(&mut tree.children[0], layout.child(0), renderer, operation);
            })
        );
    }

    fn mouse_interaction(
        &self,
        _tree: &tree::Tree,
        layout: layout::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer
    ) -> iced::advanced::mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            iced::mouse::Interaction::None
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut tree::Tree,
        layout: layout::Layout<'b>,
        _renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector
    ) -> Option<iced::advanced::overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_ref::<DropdownState>();

        if !state.is_open {
            return None;
        }

        Some(
            iced::advanced::overlay::Element::new(
                Box::new(DropdownOverlay {
                    parent: self,
                    state: tree,
                    position: translation + layout.position().as_vector(),
                    viewport: *viewport,
                })
            )
        )
    }
}

impl<'a, Message: 'a, Theme, Renderer> From<Dropdown<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a,
        Theme: button::Catalog + 'a
{
    fn from(value: Dropdown<'a, Message, Theme, Renderer>) -> Self {
        Element::new(value)
    }
}

pub struct DropdownOverlay<'a, 'b, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: button::Catalog {
    parent: &'a mut Dropdown<'b, Message, Theme, Renderer>,
    state: &'a mut tree::Tree,
    position: Vector,
    viewport: Rectangle,
}

impl<Message, Theme, Renderer> Overlay<Message, Theme, Renderer>
    for DropdownOverlay<'_, '_, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: button::Catalog
{
    fn layout(&mut self, renderer: &Renderer, _bounds: iced::Size) -> iced::advanced::layout::Node {
        let mut height = 0.0;
        let mut width = 0.0;

        let mut child_nodes = Vec::with_capacity(self.parent.contents.len());

        for i in 0..self.parent.contents.len() {
            let child = &mut self.parent.contents[i];

            let child_node = child
                .as_widget_mut()
                .layout(&mut self.state.children[i + 1], renderer, &Limits::NONE);

            let size = child_node.size();
            child_nodes.push(child_node.move_to(iced::Point::new(0.0, height)));

            if size.width > width {
                width = size.width;
            }

            height += size.height;
        }

        layout::Node
            ::with_children(iced::Size::new(width, height), child_nodes)
            .move_to(
                iced::Point::new(
                    if self.parent.from_left {
                        0.0
                    } else {
                        -width
                    },
                    if self.parent.from_top {
                        0.0
                    } else {
                        -height
                    }
                )
            )
    }

    fn mouse_interaction(
        &self,
        layout: layout::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        renderer: &Renderer
    ) -> iced::advanced::mouse::Interaction {
        if cursor.is_over(layout.bounds() + self.viewport.position().as_vector()) {
            for ((child, child_layout), child_state) in self.parent.contents
                .iter()
                .zip(layout.children())
                .zip(self.state.children[1..].iter()) {
                let interaction = child
                    .as_widget()
                    .mouse_interaction(
                        child_state,
                        child_layout,
                        cursor - self.position,
                        &(self.viewport - self.position),
                        renderer
                    );

                if interaction != mouse::Interaction::None {
                    return interaction;
                }
            }
        }

        mouse::Interaction::None
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor
    ) {
        let bounds = layout.bounds();

        renderer.with_layer(self.viewport, |renderer| {
            renderer.with_translation(self.position, |renderer| {
                if
                    let Some(background) = theme.style(
                        &self.parent.class,
                        button::Status::Active
                    ).background
                {
                    let mut frame = renderer.new_frame(bounds);

                    frame.fill_rectangle(bounds.position(), bounds.size(), background.to_fill());

                    renderer.draw_geometry(frame.into_geometry());
                }

                for ((child, child_layout), ref child_state) in self.parent.contents
                    .iter()
                    .zip(layout.children())
                    .zip(self.state.children[1..].iter()) {
                    renderer.with_layer(child_layout.bounds(), |renderer| {
                        child
                            .as_widget()
                            .draw(
                                child_state,
                                renderer,
                                theme,
                                style,
                                child_layout,
                                cursor - self.position,
                                &(self.viewport - self.position)
                            );
                    });
                }
            });
        });
    }

    fn update(
        &mut self,
        event: &iced::Event,
        layout: layout::Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>
    ) {
        for ((child, child_layout), child_state) in self.parent.contents
            .iter_mut()
            .zip(layout.children())
            .zip(self.state.children[1..].iter_mut()) {
            if let Event::Mouse(mouse::Event::CursorMoved { position }) = event {
                let event = &Event::Mouse(mouse::Event::CursorMoved {
                    position: *position - self.position,
                });

                child
                    .as_widget_mut()
                    .update(
                        child_state,
                        event,
                        child_layout,
                        cursor - self.position,
                        renderer,
                        clipboard,
                        shell,
                        &(self.viewport - self.position)
                    );
                continue;
            }

            child
                .as_widget_mut()
                .update(
                    child_state,
                    event,
                    child_layout,
                    cursor - self.position,
                    renderer,
                    clipboard,
                    shell,
                    &(self.viewport - self.position)
                );
        }
    }

    fn operate(
        &mut self,
        layout: layout::Layout<'_>,
    	renderer: &Renderer,
        operation: &mut dyn iced::advanced::graphics::core::widget::Operation
    ) {
		operation.traverse(&mut |operation| {
			for ((child, child_layout), child_state) in self.parent.contents
				.iter_mut()
				.zip(layout.children())
				.zip(self.state.children[1..].iter_mut()) {

				child.as_widget_mut().operate(child_state, child_layout, renderer, operation);
			}
		});
	}

    fn overlay<'a>(
        &'a mut self,
        _layout: layout::Layout<'a>,
        _renderer: &Renderer
    ) -> Option<iced::advanced::overlay::Element<'a, Message, Theme, Renderer>> {
        // TODO
        None
    }
}

#[derive(Default)]
pub struct DropdownState {
    is_open: bool,
}
