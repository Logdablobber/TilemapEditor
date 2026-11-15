use iced::{
    Color,
    Element,
    Event,
    Length,
    Padding,
    Pixels,
    Rectangle,
    Size,
    Vector,
    advanced::{
        Clipboard,
        Layout,
        Shell,
        Widget,
        layout,
        overlay,
        renderer,
        widget::{ Operation, Tree, tree },
    },
    alignment,
    mouse,
    widget::{ self, Id, button, canvas },
};

use crate::utils::{ extensions::point::as_vector, globals };

pub struct CustomBorder {
    pub top_left: Option<Color>,
    pub bottom_right: Option<Color>,
    pub width: f32,
}

pub struct CustomContainer<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: iced::theme::Base {
    id: Option<Id>,
    padding: Padding,
    width: Length,
    height: Length,
    max_width: f32,
    max_height: f32,
    horizontal_alignment: alignment::Horizontal,
    vertical_alignment: alignment::Vertical,
    clip: bool,
    content: Element<'a, Message, Theme, Renderer>,
    /// these are drawn from the outside-in where the first item is the outer border
    borders: Vec<CustomBorder>,
    background: Option<Color>,
    text_color: Option<Color>,
}

impl<'a, Message, Theme, Renderer> CustomContainer<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: iced::theme::Base
{
    pub fn new(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        borders: impl IntoIterator<Item = CustomBorder>
    ) -> CustomContainer<'a, Message, Theme, Renderer> {
        let content = content.into();
        let size = content.as_widget().size_hint();

        Self {
            id: None,
            padding: Padding::ZERO,
            width: size.width.fluid(),
            height: size.height.fluid(),
            max_width: f32::INFINITY,
            max_height: f32::INFINITY,
            horizontal_alignment: alignment::Horizontal::Left,
            vertical_alignment: alignment::Vertical::Top,
            clip: false,
            content: content,
            borders: borders.into_iter().collect(),
            background: None,
            text_color: None,
        }
    }

    // I stole all these functions from the official Container struct

    /// Sets the [`Id`] of the [`CustomContainer`].
    #[allow(unused)]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the [`Padding`] of the [`CustomContainer`].
    #[allow(unused)]
    pub fn padding<P: Into<Padding>>(mut self, padding: P) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the width of the [`CustomContainer`].
    #[allow(unused)]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height of the [`CustomContainer`].
    #[allow(unused)]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets the maximum width of the [`CustomContainer`].
    #[allow(unused)]
    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = max_width.into().0;
        self
    }

    /// Sets the maximum height of the [`CustomContainer`].
    #[allow(unused)]
    pub fn max_height(mut self, max_height: impl Into<Pixels>) -> Self {
        self.max_height = max_height.into().0;
        self
    }

    /// Sets the width of the [`CustomContainer`] and centers its contents horizontally.
    #[allow(unused)]
    pub fn center_x(self, width: impl Into<Length>) -> Self {
        self.width(width).align_x(alignment::Horizontal::Center)
    }

    /// Sets the height of the [`CustomContainer`] and centers its contents vertically.
    #[allow(unused)]
    pub fn center_y(self, height: impl Into<Length>) -> Self {
        self.height(height).align_y(alignment::Vertical::Center)
    }

    /// Sets the width and height of the [`CustomContainer`] and centers its contents in
    /// both the horizontal and vertical axes.
    ///
    /// This is equivalent to chaining [`center_x`] and [`center_y`].
    ///
    /// [`center_x`]: Self::center_x
    /// [`center_y`]: Self::center_y
    #[allow(unused)]
    pub fn center(self, length: impl Into<Length>) -> Self {
        let length = length.into();

        self.center_x(length).center_y(length)
    }

    /// Sets the width of the [`CustomContainer`] and aligns its contents to the left.
    #[allow(unused)]
    pub fn align_left(self, width: impl Into<Length>) -> Self {
        self.width(width).align_x(alignment::Horizontal::Left)
    }

    /// Sets the width of the [`CustomContainer`] and aligns its contents to the right.
    #[allow(unused)]
    pub fn align_right(self, width: impl Into<Length>) -> Self {
        self.width(width).align_x(alignment::Horizontal::Right)
    }

    /// Sets the height of the [`CustomContainer`] and aligns its contents to the top.
    #[allow(unused)]
    pub fn align_top(self, height: impl Into<Length>) -> Self {
        self.height(height).align_y(alignment::Vertical::Top)
    }

    /// Sets the height of the [`CustomContainer`] and aligns its contents to the bottom.
    #[allow(unused)]
    pub fn align_bottom(self, height: impl Into<Length>) -> Self {
        self.height(height).align_y(alignment::Vertical::Bottom)
    }

    /// Sets the content alignment for the horizontal axis of the [`CustomContainer`].
    #[allow(unused)]
    pub fn align_x(mut self, alignment: impl Into<alignment::Horizontal>) -> Self {
        self.horizontal_alignment = alignment.into();
        self
    }

    /// Sets the content alignment for the vertical axis of the [`CustomContainer`].
    #[allow(unused)]
    pub fn align_y(mut self, alignment: impl Into<alignment::Vertical>) -> Self {
        self.vertical_alignment = alignment.into();
        self
    }

    /// Sets whether the contents of the [`CustomContainer`] should be clipped on
    /// overflow.
    #[allow(unused)]
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    pub fn background(mut self, background: Color) -> Self {
        self.background = Some(background);
        self
    }

    pub fn text_color(mut self, text: Color) -> Self {
        self.text_color = Some(text);
        self
    }
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for CustomContainer<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: iced::theme::Base
{
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: self.width,
            height: self.height,
        }
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits
    ) -> layout::Node {
        widget::container::layout(
            limits,
            self.width,
            self.height,
            self.max_width,
            self.max_height,
            self.padding,
            self.horizontal_alignment,
            self.vertical_alignment,
            |limits| { self.content.as_widget_mut().layout(tree, renderer, limits) }
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation
    ) {
        operation.container(self.id.as_ref(), layout.bounds());
        operation.traverse(
            &mut (|operation| {
                self.content
                    .as_widget_mut()
                    .operate(tree, layout.children().next().unwrap(), renderer, operation);
            })
        );
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle
    ) {
        self.content
            .as_widget_mut()
            .update(
                tree,
                event,
                layout.children().next().unwrap(),
                cursor,
                renderer,
                clipboard,
                shell,
                viewport
            );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer
    ) -> mouse::Interaction {
        self.content
            .as_widget()
            .mouse_interaction(tree, layout.children().next().unwrap(), cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _renderer_style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle
    ) {
        let bounds = layout.bounds();

        if let Some(clipped_viewport) = bounds.intersection(viewport) {
            let clipped_rect = draw_borders(
                renderer,
                &clipped_viewport,
                &bounds,
                self.background.unwrap_or_else(|| theme.palette().unwrap().background),
                &self.borders
            );

            // draw contents
            renderer.with_layer(if self.clip { clipped_rect } else { *viewport }, |renderer| {
                self.content.as_widget().draw(
                    tree,
                    renderer,
                    theme,
                    &(renderer::Style {
                        text_color: self.text_color.unwrap_or_else(
                            || theme.palette().unwrap().text
                        ),
                    }),
                    layout.children().next().unwrap(),
                    cursor,
                    if self.clip {
                        &clipped_rect
                    } else {
                        viewport
                    }
                );
            });
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(tree, layout.children().next().unwrap(), renderer, viewport, translation)
    }
}

impl<'a, Message: 'a, Theme, Renderer> Into<Element<'a, Message, Theme, Renderer>>
    for CustomContainer<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a,
        Theme: iced::theme::Base + 'a
{
    fn into(self) -> Element<'a, Message, Theme, Renderer> {
        Element::new(self)
    }
}

pub fn inset_container<'a, Message, Theme, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>
)
    -> CustomContainer<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a,
        Theme: iced::theme::Base + 'a
{
    let borders = [
        CustomBorder {
            top_left: Some(globals::DARK_GRAY),
            bottom_right: Some(globals::WHITE),
            width: globals::PIXEL_SIZE,
        },
    ];

    CustomContainer::new(contents, borders).background(globals::GRAY)
}

pub fn extruded_container<'a, Message, Theme, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>
)
    -> CustomContainer<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a,
        Theme: iced::theme::Base + 'a
{
    let borders = [
        CustomBorder {
            top_left: Some(globals::WHITE),
            bottom_right: Some(globals::BLACK),
            width: globals::PIXEL_SIZE,
        },
        CustomBorder {
            top_left: Some(globals::LIGHT_GRAY),
            bottom_right: Some(globals::DARK_GRAY),
            width: globals::PIXEL_SIZE,
        },
    ];

    CustomContainer::new(contents, borders).background(globals::GRAY)
}

/// For dropdowns and increment/decrement buttons
pub fn inverted_extruded_container<'a, Message, Theme, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>
)
    -> CustomContainer<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a,
        Theme: iced::theme::Base + 'a
{
    let borders = [
        CustomBorder {
            top_left: Some(globals::GRAY),
            bottom_right: Some(globals::BLACK),
            width: globals::PIXEL_SIZE,
        },
        CustomBorder {
            top_left: Some(globals::WHITE),
            bottom_right: Some(globals::DARK_GRAY),
            width: globals::PIXEL_SIZE,
        },
    ];

    CustomContainer::new(contents, borders).background(globals::GRAY)
}

pub fn title_button_container<'a, Message, Theme, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>
)
    -> CustomContainer<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a,
        Theme: iced::theme::Base + 'a
{
    let borders = [
        CustomBorder {
            top_left: Some(globals::WHITE),
            bottom_right: Some(globals::BLACK),
            width: globals::PIXEL_SIZE,
        },
        CustomBorder {
            top_left: None,
            bottom_right: Some(globals::DARK_GRAY),
            width: globals::PIXEL_SIZE,
        },
    ];

    CustomContainer::new(contents, borders).background(globals::GRAY)
}

pub fn button_container<'a, Message, Theme, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>,
    status: button::Status
)
    -> CustomContainer<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: iced::theme::Base
{
    match status {
        button::Status::Active | button::Status::Disabled => {
            let borders = [
                CustomBorder {
                    top_left: Some(globals::WHITE),
                    bottom_right: Some(globals::BLACK),
                    width: globals::PIXEL_SIZE,
                },
                CustomBorder {
                    top_left: None,
                    bottom_right: Some(globals::DARK_GRAY),
                    width: globals::PIXEL_SIZE,
                },
            ];

            CustomContainer::new(contents, borders)
                .background(globals::GRAY)
                .text_color(globals::DARK_GRAY)
        }
        button::Status::Hovered => {
            let borders = [
                CustomBorder {
                    top_left: Some(globals::BLACK),
                    bottom_right: Some(globals::BLACK),
                    width: globals::PIXEL_SIZE,
                },
                CustomBorder {
                    top_left: Some(globals::WHITE),
                    bottom_right: Some(globals::BLACK),
                    width: globals::PIXEL_SIZE,
                },
                CustomBorder {
                    top_left: None,
                    bottom_right: Some(globals::DARK_GRAY),
                    width: globals::PIXEL_SIZE,
                },
            ];

            CustomContainer::new(contents, borders).background(globals::GRAY)
        }
        button::Status::Pressed => {
            let borders = [
                CustomBorder {
                    top_left: Some(globals::BLACK),
                    bottom_right: Some(globals::WHITE),
                    width: globals::PIXEL_SIZE,
                },
                CustomBorder {
                    top_left: Some(globals::DARK_GRAY),
                    bottom_right: Some(globals::GRAY),
                    width: globals::PIXEL_SIZE,
                },
            ];

            CustomContainer::new(contents, borders).background(globals::GRAY)
        }
    }
}

pub fn white_inset_container<'a, Message, Theme, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>
)
    -> CustomContainer<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: iced::theme::Base
{
    let borders = [
        CustomBorder {
            top_left: Some(globals::DARK_GRAY),
            bottom_right: Some(globals::WHITE),
            width: globals::PIXEL_SIZE,
        },
        CustomBorder {
            top_left: Some(globals::BLACK),
            bottom_right: Some(globals::GRAY),
            width: globals::PIXEL_SIZE,
        },
    ];

    CustomContainer::new(contents, borders).background(globals::WHITE)
}

pub fn gray_inset_container<'a, Message, Theme, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>
)
    -> CustomContainer<'a, Message, Theme, Renderer>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: iced::theme::Base
{
    let borders = [
        CustomBorder {
            top_left: Some(globals::DARK_GRAY),
            bottom_right: Some(globals::WHITE),
            width: globals::PIXEL_SIZE,
        },
        CustomBorder {
            top_left: Some(globals::BLACK),
            bottom_right: Some(globals::GRAY),
            width: globals::PIXEL_SIZE,
        },
    ];

    CustomContainer::new(contents, borders).background(globals::GRAY)
}

pub fn draw_borders<'b, Renderer>(
    renderer: &mut Renderer,
    viewport: &Rectangle,
    bounds: &Rectangle,
    background: Color,
    borders: impl IntoIterator<Item = &'b CustomBorder>
) -> Rectangle
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'b
{
    let (mut pos, mut size) = Default::default();

    renderer.with_layer(*viewport, |renderer| {
        renderer.with_translation(viewport.position().as_vector(), |renderer| {
            let mut frame = canvas::Frame::new(renderer, viewport.size());

            // if the top left or top right border is None,
            // then we do not add inset
            let mut top_left_inset = 0.0;
            let mut bottom_right_inset = 0.0;

            for border in borders {
                let pos = iced::Point::new(top_left_inset, top_left_inset);

                if let Some(bottom_right) = border.bottom_right {
                    frame.fill_rectangle(
                        pos,
                        Size::new(
                            bounds.width - top_left_inset - bottom_right_inset,
                            bounds.height - top_left_inset - bottom_right_inset
                        ),
                        bottom_right
                    );
                    bottom_right_inset += border.width;
                }

                if let Some(top_left) = border.top_left {
                    // if the borders are both the same color, we do not need to draw both
                    if border.top_left != border.bottom_right {
                        frame.fill_rectangle(
                            pos,
                            Size::new(
                                bounds.width - top_left_inset - bottom_right_inset,
                                bounds.height - top_left_inset - bottom_right_inset
                            ),
                            top_left
                        );
                    }
                    top_left_inset += border.width;
                }
            }

            // draw background
            pos = iced::Point::new(top_left_inset, top_left_inset);
            size = Size::new(
                bounds.width - top_left_inset - bottom_right_inset,
                bounds.height - top_left_inset - bottom_right_inset
            );

            frame.fill_rectangle(pos, size, background);

            renderer.draw_geometry(frame.into_geometry());
        });
    });

    return Rectangle::new(pos + viewport.position().as_vector(), size);
}
