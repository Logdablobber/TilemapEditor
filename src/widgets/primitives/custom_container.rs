use iced::{
    Background,
    Color,
    Element,
    Event,
    Length,
    Padding,
    Pixels,
    Point,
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
    theme::Base as _,
    widget::{ self, Id, canvas::{ self, LineDash, Stroke, path }, container },
};

use crate::{ theme::Theme, utils::{ extensions::{ color::to_fill, point::as_vector }, globals } };

#[derive(Default, Clone, Debug, PartialEq)]
pub enum DynamicBorder {
    #[default]
    None,
    Normal(container::Style),
    Layered(Vec<LayeredBorder>),
}

impl DynamicBorder {
    pub fn get_size(&self) -> Padding {
        match self {
            DynamicBorder::Normal(style) => { Padding::new(style.border.width) }
            DynamicBorder::Layered(borders) => {
                let mut top_left = 0.0;
                let mut bottom_right = 0.0;

                for border in borders {
                    if border.top_left.is_some() {
                        top_left += border.width;
                    }

                    if border.bottom_right.is_some() {
                        bottom_right += border.width;
                    }
                }

                Padding {
                    top: top_left,
                    left: top_left,
                    right: bottom_right,
                    bottom: bottom_right,
                }
            }
            _ => { Padding::default() }
        }
    }
}

#[derive(Default, Clone, Debug, PartialEq)]
pub enum DynamicBackground {
    #[default]
    None,
    Normal(Background),
    Dithered(DitheredBackground),
}

impl From<Background> for DynamicBackground {
    fn from(value: Background) -> Self {
        DynamicBackground::Normal(value)
    }
}

impl From<Color> for DynamicBackground {
    fn from(value: Color) -> Self {
        DynamicBackground::Normal(value.into())
    }
}

impl PartialEq<Color> for DynamicBackground {
    fn eq(&self, other: &Color) -> bool {
        if let DynamicBackground::Normal(Background::Color(color)) = self {
            return color == other;
        }
        return false;
    }
}

impl PartialEq<Background> for DynamicBackground {
    fn eq(&self, other: &Background) -> bool {
        if let DynamicBackground::Normal(background) = self {
            return background == other;
        }
        return false;
    }
}

#[derive(Default, Clone, Debug, Copy, PartialEq)]
pub struct DitheredBackground {
    pub background: Color,
    pub dither_color: Color,
    pub dither_size: f32,
}

#[derive(Default, Clone, Debug, Copy, PartialEq)]
pub struct LayeredBorder {
    pub top_left: Option<Color>,
    pub bottom_right: Option<Color>,
    pub width: f32,
}

pub struct CustomContainer<'a, Message, Renderer = iced::Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer {
    id: Option<Id>,
    padding: Padding,
    width: Length,
    height: Length,
    max_width: f32,
    max_height: f32,
    horizontal_alignment: alignment::Horizontal,
    vertical_alignment: alignment::Vertical,
    clip: bool,
    pad_border: bool,
    content: Element<'a, Message, Theme, Renderer>,
    /// these are drawn from the outside-in where the first item is the outer border
    border: DynamicBorder,
    background: Option<DynamicBackground>,
    text_color: Option<Color>,
}

impl<'a, Message, Renderer> CustomContainer<'a, Message, Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer
{
    pub fn new(
        content: impl Into<Element<'a, Message, Theme, Renderer>>
    ) -> CustomContainer<'a, Message, Renderer> {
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
            pad_border: false,
            content: content,
            border: DynamicBorder::None,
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
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    /// Sets whether the contents of the [`CustomContainer`] should be should be
    /// padded based on the size of the [`DynamicBorder`].
    pub fn pad_border(mut self, pad: bool) -> Self {
        self.pad_border = pad;
        self
    }

    pub fn style(mut self, style: container::Style) -> Self {
        self.border = DynamicBorder::Normal(style);
        self
    }

    pub fn layered_border(mut self, borders: impl IntoIterator<Item = LayeredBorder>) -> Self {
        self.border = DynamicBorder::Layered(borders.into_iter().collect());
        self
    }

    pub fn background(mut self, background: Color) -> Self {
        self.background = Some(DynamicBackground::Normal(background.into()));
        self
    }

    pub fn dithered(mut self, dither: DitheredBackground) -> Self {
        self.background = Some(DynamicBackground::Dithered(dither));
        self
    }

    pub fn text_color(mut self, text: Color) -> Self {
        self.text_color = Some(text);
        self
    }
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer>
    for CustomContainer<'a, Message, Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer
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
        let padding = if !self.pad_border {
            self.padding
        } else {
            match &self.border {
                DynamicBorder::Layered(borders) => {
                    let mut top_left = 0.0;
                    let mut bottom_right = 0.0;

                    for border in borders {
                        if border.top_left.is_some() {
                            top_left += border.width;
                        }

                        if border.bottom_right.is_some() {
                            bottom_right += border.width;
                        }
                    }

                    Padding::default()
                        .top(self.padding.top + top_left)
                        .left(self.padding.left + top_left)
                        .bottom(self.padding.bottom + bottom_right)
                        .right(self.padding.right + bottom_right)
                }
                DynamicBorder::Normal(style) if style.border.width != 0.0 => {
                    let border_width = style.border.width;

                    Padding::default()
                        .top(self.padding.top + border_width)
                        .left(self.padding.left + border_width)
                        .bottom(self.padding.bottom + border_width)
                        .right(self.padding.right + border_width)
                }
                _ => self.padding,
            }
        };

        widget::container::layout(
            limits,
            self.width,
            self.height,
            self.max_width,
            self.max_height,
            padding,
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

        let clipped_bounds = draw_borders(
            renderer,
            viewport,
            &bounds,
            self.background
                .clone()
                .unwrap_or_else(|| DynamicBackground::Normal(theme.background.clone().into())),
            &self.border
        );

        if let Some(clipped_viewport) = clipped_bounds.intersection(viewport) {
            renderer.with_layer(if self.clip { clipped_viewport } else { *viewport }, |renderer| {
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
                        &clipped_viewport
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

impl<'a, Message: Clone + 'a, Renderer> Into<Element<'a, Message, Theme, Renderer>>
    for CustomContainer<'a, Message, Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a
{
    fn into(self) -> Element<'a, Message, Theme, Renderer> {
        Element::new(self)
    }
}

pub fn inset_container<'a, Message, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>,
    theme: &Theme
) -> CustomContainer<'a, Message, Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a
{
    let dyn_border = theme.inset_border.clone().unwrap_or_else(|| theme.default_border.clone());

    match dyn_border {
        DynamicBorder::Layered(borders) =>
            CustomContainer::new(contents).layered_border(borders).background(theme.background),
        DynamicBorder::Normal(style) =>
            CustomContainer::new(contents).style(style).background(theme.background),
        _ => unimplemented!(),
    }
}

pub fn extruded_container<'a, Message, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>,
    theme: &Theme
) -> CustomContainer<'a, Message, Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a
{
    let dyn_border = theme.extruded_border.clone().unwrap_or_else(|| theme.default_border.clone());

    match dyn_border {
        DynamicBorder::Layered(borders) =>
            CustomContainer::new(contents).layered_border(borders).background(theme.background),
        DynamicBorder::Normal(style) =>
            CustomContainer::new(contents).style(style).background(theme.background),
        _ => unimplemented!(),
    }
}

/// For dropdowns and increment/decrement buttons
pub fn inset_container2<'a, Message, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>,
    theme: &Theme
) -> CustomContainer<'a, Message, Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a
{
    let dyn_border = theme.extruded_border2
        .clone()
        .unwrap_or_else(||
            theme.extruded_border.clone().unwrap_or_else(|| theme.default_border.clone())
        );

    match dyn_border {
        DynamicBorder::Layered(borders) =>
            CustomContainer::new(contents).layered_border(borders).background(globals::GRAY),
        DynamicBorder::Normal(style) =>
            CustomContainer::new(contents).style(style).background(globals::GRAY),
        _ => unimplemented!(),
    }
}

pub fn inset_content_container<'a, Message, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>,
    theme: &Theme
) -> CustomContainer<'a, Message, Renderer>
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a
{
    let dyn_border = theme.inset_content_border
        .clone()
        .unwrap_or_else(||
            theme.inset_border.clone().unwrap_or_else(|| theme.default_border.clone())
        );

    match dyn_border {
        DynamicBorder::Layered(borders) =>
            CustomContainer::new(contents).layered_border(borders).background(globals::WHITE),
        DynamicBorder::Normal(style) =>
            CustomContainer::new(contents).style(style).background(globals::WHITE),
        _ => unimplemented!(),
    }
}

// TODO: Implement Shadow
pub fn draw_borders<'b, Renderer>(
    renderer: &mut Renderer,
    viewport: &Rectangle,
    bounds: &Rectangle,
    background: DynamicBackground,
    borders: &DynamicBorder
) -> Rectangle
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'b
{
    let offset = bounds.position().as_vector();

    match borders {
        DynamicBorder::Layered(borders) => {
            let (mut pos, mut size) = Default::default();

            renderer.with_layer(*viewport, |renderer| {
                let mut frame = canvas::Frame::with_bounds(renderer, *viewport);
                frame.translate(offset);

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
                renderer.draw_geometry(frame.into_geometry());

                // draw background
                pos = iced::Point::new(top_left_inset, top_left_inset) + offset;
                size = Size::new(
                    bounds.width - top_left_inset - bottom_right_inset,
                    bounds.height - top_left_inset - bottom_right_inset
                );

                draw_background(renderer, background, &Rectangle::new(pos, size), viewport);
            });

            return Rectangle::new(pos, size);
        }
        DynamicBorder::Normal(style) => {
            container::draw_background(renderer, style, *bounds);

            let pos = Point::new(style.border.width, style.border.width);
            let size = Size::new(
                bounds.width - style.border.width * 2.0,
                bounds.height - style.border.width * 2.0
            );

            return Rectangle::new(pos, size);
        }
        _ => {
            draw_background(renderer, background, bounds, viewport);

            return *bounds;
        }
    }
}

// TODO: make DynamicBackground here a borrow
pub fn draw_background<'b, Renderer>(
    renderer: &mut Renderer,
    background: DynamicBackground,
    bounds: &Rectangle,
    viewport: &Rectangle
)
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'b
{
    match background {
        DynamicBackground::Normal(background) => {
            renderer.with_layer(*viewport, |renderer| {
                renderer.with_translation(bounds.position().as_vector(), |renderer| {
                    let mut frame = canvas::Frame::new(renderer, bounds.size());

                    frame.fill_rectangle(Point::ORIGIN, bounds.size(), background.to_fill());

                    renderer.draw_geometry(frame.into_geometry());
                });
            });
        }
        DynamicBackground::Dithered(dither) => {
            dither_rect(
                renderer,
                bounds,
                dither.background,
                dither.dither_color,
                dither.dither_size,
                viewport
            );
        }
        DynamicBackground::None => {}
    }
}

pub fn dither_rect<'b, Renderer>(
    renderer: &mut Renderer,
    bounds: &Rectangle,
    background: Color,
    dither: Color,
    dither_size: f32,
    viewport: &Rectangle
)
    where Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer
{
    renderer.with_layer(*viewport, |renderer| {
        renderer.with_translation(bounds.position().as_vector(), |renderer| {
            let mut frame = canvas::Frame::new(renderer, bounds.size());

            frame.fill_rectangle(Point::ORIGIN, bounds.size(), background);

            let segments = [dither_size, dither_size];

            let mut stroke = Stroke::default().with_color(dither).with_width(dither_size);
            stroke.line_dash = LineDash {
                segments: &segments,
                offset: 0,
            };

            let line_count = (bounds.width / dither_size).ceil() as usize;
            for i in 0..line_count {
                let i_f32 = i as f32;

                let x = i_f32 * dither_size + dither_size * 0.5;
                let y = if i % 2 == 0 { dither_size } else { 0.0 };

                let path = path::Path::line(Point::new(x, y), Point::new(x, y + bounds.height));

                frame.stroke(&path, stroke);
            }

            renderer.draw_geometry(frame.into_geometry());
        });
    });
}
