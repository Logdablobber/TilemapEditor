use iced::{
    Element, Rectangle, Vector, advanced::{ Overlay, Widget, layout::{ self, Limits }, widget::tree }, widget::{button, canvas},
};

use crate::utils::extensions::point::as_vector;

pub struct Dropdown<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
	Theme: button::Catalog {
    button: Element<'a, Message, Theme, Renderer>,
    contents: Vec<Element<'a, Message, Theme, Renderer>>,
	from_top: bool,
	from_left: bool,
}

impl<'a, Message, Theme, Renderer> Dropdown<'a, Message, Theme, Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
	Theme: button::Catalog
{
    pub fn new(
        button: impl Into<Element<'a, Message, Theme, Renderer>>,
        contents: impl IntoIterator<Item = Element<'a, Message, Theme, Renderer>>
    ) -> Self {
        Self {
            button: button.into(),
            contents: contents.into_iter().collect(),
			from_left: true,
			from_top: true
        }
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
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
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
        self.button.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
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

	fn overlay<'b>(
		&'b mut self,
		tree: &'b mut tree::Tree,
		_layout: layout::Layout<'b>,
		_renderer: &Renderer,
		viewport: &Rectangle,
		translation: Vector,
	) -> Option<iced::advanced::overlay::Element<'b, Message, Theme, Renderer>>
	{
		let state = tree.state.downcast_ref::<DropdownState>();

		if !state.is_open {
			return None;
		}

		Some(iced::advanced::overlay::Element::new(Box::new(DropdownOverlay {
			parent: self,
			state: tree,
			position: translation,
			viewport: *viewport
		})))
	}
}

pub struct DropdownOverlay<'a, 'b, Message, Theme, Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
	Theme: button::Catalog {
    parent: &'a mut Dropdown<'b, Message, Theme, Renderer>,
    state: &'a mut tree::Tree,
    position: Vector,
    viewport: Rectangle,
}

impl<Message, Theme, Renderer> Overlay<Message, Theme, Renderer>
    for DropdownOverlay<'_, '_, Message, Theme, Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
	Theme: button::Catalog
{
    fn layout(&mut self, renderer: &Renderer, _bounds: iced::Size) -> iced::advanced::layout::Node {
        let mut height = 0.0;
        let mut width = 0.0;

        let mut child_nodes = Vec::with_capacity(self.parent.contents.len());

        for i in 0..self.parent.contents.len() {
            let child = &mut self.parent.contents[i];

            let child_layout = child
                .as_widget_mut()
                .layout(&mut self.state.children[i], renderer, &Limits::NONE);

            let size = child_layout.size();
            child_nodes.push(layout::Node::new(size).move_to(iced::Point::new(0.0, height)));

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

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor
    ) {
        let bounds = layout.bounds();

        let translation = bounds.position().as_vector();

        renderer.with_layer(self.viewport, |renderer| {
            renderer.with_translation(translation, |renderer| {
				if let Some(background) = theme.style(theme.).background
                let mut frame = canvas::Frame::new(renderer, bounds.size());

                frame.fill_rectangle(
                    iced::Point::ORIGIN,
                    bounds.size(),
                    theme.style().background.
                );

                renderer.draw_geometry(frame.into_geometry());

                for ((child, child_layout), ref child_state) in self.parent.contents
                    .iter()
                    .zip(layout.children())
                    .zip(self.state.children[1..].iter()) {
                    let child_bounds = child_layout.bounds();

                    let child_translation = child_bounds.position().as_vector();

                    renderer.with_layer(child_bounds, |renderer| {
                        renderer.with_translation(child_translation, |renderer| {
                            child
                                .as_widget()
                                .draw(
                                    child_state,
                                    renderer,
                                    theme,
                                    style,
                                    child_layout,
                                    cursor,
                                    &(self.viewport - translation - child_translation)
                                );
                        });
                    });
                }
            });
        });
    }
}

#[derive(Default)]
pub struct DropdownState {
    is_open: bool,
}