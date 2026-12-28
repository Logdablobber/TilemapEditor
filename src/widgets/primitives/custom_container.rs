use iced::{
    Background, Border, Color, Element, Event, Length, Padding, Pixels, Point, Rectangle, Shadow,
    Size, Vector,
    advanced::{
        Clipboard, Layout, Shell, Widget, layout, overlay,
        renderer::{self, Quad},
        widget::{Operation, Tree, tree},
    },
    alignment, mouse,
    widget::{self, Id},
};

use crate::{log, theme::Theme, utils::extensions::point::as_vector};

pub fn custom_container<'a, Message, Theme, Renderer>(
    contents: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> CustomContainer<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Theme: Catalog + 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
{
    CustomContainer::new(contents)
}

pub struct CustomContainer<'a, Message, Theme, Renderer = iced::Renderer>
where
    Theme: Catalog,
    Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
{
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
    text_color: Option<Color>,
    class: <Theme as Catalog>::Class<'a>,
}

impl<'a, Message, Theme, Renderer> CustomContainer<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
    Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
{
    pub fn new(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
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
            text_color: None,
            class: <Theme as Catalog>::default(),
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

    /// Sets the style of the [`CustomContainer`].
    #[must_use]
    pub fn style(mut self, style: impl (Fn(&Theme) -> Style) + 'a) -> Self
    where
        Theme::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.class = (Box::new(style) as StyleFn<'a, Theme>).into();
        self
    }

    /// Sets the style class of the [`CustomContainer`].
    #[must_use]
    pub fn class(mut self, class: impl Into<Theme::Class<'a>>) -> Self {
        self.class = class.into();
        self
    }
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for CustomContainer<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
    Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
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
        limits: &layout::Limits,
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
            |limits| self.content.as_widget_mut().layout(tree, renderer, limits),
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(self.id.as_ref(), layout.bounds());
        operation.traverse(
            &mut (|operation| {
                self.content.as_widget_mut().operate(
                    tree,
                    layout.children().next().unwrap(),
                    renderer,
                    operation,
                );
            }),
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
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            tree,
            event,
            layout.children().next().unwrap(),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            tree,
            layout.children().next().unwrap(),
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        renderer_style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let style = Catalog::style(theme, &self.class);

        let clipped_bounds = draw_borders(renderer, viewport, &bounds, &style);

        if let Some(clipped_viewport) = clipped_bounds.intersection(viewport) {
            renderer.with_layer(
                if self.clip {
                    clipped_viewport
                } else {
                    *viewport
                },
                |renderer| {
                    self.content.as_widget().draw(
                        tree,
                        renderer,
                        theme,
                        &(renderer::Style {
                            text_color: self.text_color.unwrap_or(renderer_style.text_color),
                        }),
                        layout.children().next().unwrap(),
                        cursor,
                        if self.clip {
                            &clipped_viewport
                        } else {
                            viewport
                        },
                    );
                },
            );
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            tree,
            layout.children().next().unwrap(),
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message, Theme, Renderer> Into<Element<'a, Message, Theme, Renderer>>
    for CustomContainer<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Theme: Catalog + 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a,
{
    fn into(self) -> Element<'a, Message, Theme, Renderer> {
        Element::new(self)
    }
}

pub fn draw_borders<'b, Renderer>(
    renderer: &mut Renderer,
    viewport: &Rectangle,
    bounds: &Rectangle,
    style: &Style,
) -> Rectangle
where
    Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'b,
{
    if style.background.is_none() {
        return *bounds;
    }

    let offset = bounds.position().as_vector();

    match &style.border {
        DynamicBorder::Layered(borders) => {
            let (mut pos, mut size) = Default::default();

            renderer.with_layer(*viewport, |renderer| {
                renderer.with_translation(offset, |renderer| {
                    // draw shadow
                    if style.shadow.color != Color::TRANSPARENT {
                        renderer.fill_quad(
                            Quad {
                                bounds: Rectangle::new(Point::ORIGIN, bounds.size()),
                                shadow: style.shadow,
                                snap: style.snap,
                                ..Default::default()
                            },
                            Color::WHITE,
                        );
                    }

                    // if the top left or top right border is None,
                    // then we do not add inset
                    let mut top_left_inset = 0.0;
                    let mut bottom_right_inset = 0.0;

                    for border in borders {
                        let pos = iced::Point::new(top_left_inset, top_left_inset);

                        if let Some(bottom_right) = border.bottom_right {
                            renderer.fill_quad(
                                Quad {
                                    bounds: Rectangle::new(
                                        pos,
                                        Size::new(
                                            bounds.width - top_left_inset - bottom_right_inset,
                                            bounds.height - top_left_inset - bottom_right_inset,
                                        ),
                                    ),
                                    snap: style.snap,
                                    ..Default::default()
                                },
                                bottom_right,
                            );

                            bottom_right_inset += border.width;
                        }

                        if let Some(top_left) = border.top_left {
                            // if the borders are both the same color, we do not need to draw both
                            if border.top_left != border.bottom_right {
                                renderer.fill_quad(
                                    Quad {
                                        bounds: Rectangle::new(
                                            pos,
                                            Size::new(
                                                bounds.width - top_left_inset - bottom_right_inset,
                                                bounds.height - top_left_inset - bottom_right_inset,
                                            ),
                                        ),
                                        snap: style.snap,
                                        ..Default::default()
                                    },
                                    top_left,
                                );
                            }

                            top_left_inset += border.width;
                        }
                    }

                    // draw background
                    pos = iced::Point::new(top_left_inset, top_left_inset) + offset;
                    size = Size::new(
                        bounds.width - top_left_inset - bottom_right_inset,
                        bounds.height - top_left_inset - bottom_right_inset,
                    );

                    draw_background(
                        renderer,
                        style.background.as_ref().unwrap(),
                        Shadow::default(),
                        style.snap,
                        &Rectangle::new(pos - offset, size),
                        &(*viewport - offset),
                    );
                });
            });

            return Rectangle::new(pos, size);
        }
        DynamicBorder::Normal(border) => {
            draw_background(
                renderer,
                style.background.as_ref().unwrap(),
                style.shadow,
                style.snap,
                bounds,
                viewport,
            );

            let pos = Point::new(border.width, border.width);
            let size = Size::new(
                bounds.width - border.width * 2.0,
                bounds.height - border.width * 2.0,
            );

            return Rectangle::new(pos, size);
        }
        _ => {
            draw_background(
                renderer,
                &style.background.as_ref().unwrap(),
                style.shadow,
                style.snap,
                bounds,
                viewport,
            );

            return *bounds;
        }
    }
}

pub fn draw_background<'b, Renderer>(
    renderer: &mut Renderer,
    background: &DynamicBackground,
    shadow: Shadow,
    snap: bool,
    bounds: &Rectangle,
    viewport: &Rectangle,
) where
    Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'b,
{
    match background {
        DynamicBackground::Normal(background) => {
            renderer.with_layer(*viewport, |renderer| {
                renderer.fill_quad(
                    Quad {
                        bounds: *bounds,
                        shadow: shadow,
                        snap: snap,
                        ..Default::default()
                    },
                    *background,
                );
            });
        }
        DynamicBackground::Dithered(dither) => {
            dither_rect(renderer, dither, snap, shadow, bounds, viewport);
        }
        DynamicBackground::None => {}
    }
}

pub fn dither_rect<'b, Renderer>(
    renderer: &mut Renderer,
    dither: &DitheredBackground,
    snap: bool,
    shadow: Shadow,
    bounds: &Rectangle,
    viewport: &Rectangle,
) where
    Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
{
    let dither_size = Size::new(dither.dither_size, dither.dither_size);

    renderer.with_layer(*viewport, |renderer| {
        renderer.with_translation(bounds.position().as_vector(), |renderer| {
            renderer.fill_quad(
                Quad {
                    bounds: *bounds,
                    shadow: shadow,
                    snap: snap,
                    ..Default::default()
                },
                dither.background,
            );

            for y in 0..(bounds.height / dither_size.height).ceil() as i32 {
                let y_f32 = y as f32;

                for x in 0..(bounds.width / dither_size.width).ceil() as i32 {
                    let x_f32 = x as f32;

                    renderer.fill_quad(
                        Quad {
                            bounds: Rectangle::new(
                                Point::new(x_f32 * dither_size.width, y_f32 * dither_size.height),
                                dither_size,
                            ),
                            snap: snap,
                            ..Default::default()
                        },
                        dither.dither_color,
                    );
                }
            }
        });
    });
}

#[derive(Default, Clone, Debug, PartialEq)]
pub enum DynamicBorder {
    #[default]
    None,
    Normal(Border),
    Layered(Vec<LayeredBorder>),
}

impl DynamicBorder {
    pub fn get_size(&self) -> Padding {
        match self {
            DynamicBorder::Normal(border) => Padding::new(border.width),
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
            _ => Padding::default(),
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

/// The appearance of a container.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    /// The text [`Color`] of the container.
    pub text_color: Option<Color>,
    /// The [`DynamicBackground`] of the container.
    pub background: Option<DynamicBackground>,
    /// The [`DynamicBorder`] of the container.
    pub border: DynamicBorder,
    /// The [`Shadow`] of the container.
    pub shadow: Shadow,
    /// Whether the container should be snapped to the pixel grid.
    pub snap: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            text_color: None,
            background: None,
            border: DynamicBorder::default(),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}
/// The theme catalog of a [`CustomContainer`].
pub trait Catalog {
    /// The item class of the [`Catalog`].
    type Class<'a>;

    /// The default class produced by the [`Catalog`].
    fn default<'a>() -> Self::Class<'a>;

    /// The [`Style`] of a class with the given status.
    fn style(&self, class: &Self::Class<'_>) -> Style;
}

/// A styling function for a [`CustomContainer`].
pub type StyleFn<'a, Theme> = Box<dyn (Fn(&Theme) -> Style) + 'a>;

impl<Theme> From<Style> for StyleFn<'_, Theme> {
    fn from(style: Style) -> Self {
        Box::new(move |_theme| style.clone())
    }
}

impl Catalog for Theme {
    type Class<'a> = StyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(transparent)
    }

    fn style(&self, class: &Self::Class<'_>) -> Style {
        class(self)
    }
}

/// A transparent [`CustomContainer`].
pub fn transparent<Theme>(_theme: &Theme) -> Style {
    Style::default()
}

pub fn inset_container(theme: &Theme) -> Style {
    Style {
        text_color: Some(theme.text_color),
        background: Some(theme.background.into()),
        border: theme
            .inset_border
            .clone()
            .unwrap_or_else(|| theme.default_border.clone()),
        shadow: theme.container_shadow,
        snap: theme.snap,
    }
}

pub fn extruded_container(theme: &Theme) -> Style {
    Style {
        text_color: Some(theme.text_color),
        background: Some(theme.background.into()),
        border: theme
            .extruded_border
            .clone()
            .unwrap_or_else(|| theme.default_border.clone()),
        shadow: theme.container_shadow,
        snap: theme.snap,
    }
}

/// for dropdowns and increment/decrement buttons
pub fn extruded_container2(theme: &Theme) -> Style {
    Style {
        text_color: Some(theme.text_color),
        background: Some(theme.background.into()),
        border: theme.extruded_border2.clone().unwrap_or_else(|| {
            theme
                .extruded_border
                .clone()
                .unwrap_or_else(|| theme.default_border.clone())
        }),
        shadow: theme.container_shadow,
        snap: theme.snap,
    }
}

pub fn inset_content_container(theme: &Theme) -> Style {
    Style {
        text_color: Some(theme.text_color),
        background: Some(theme.content_background.into()),
        border: theme.inset_content_border.clone().unwrap_or_else(|| {
            theme
                .inset_border
                .clone()
                .unwrap_or_else(|| theme.default_border.clone())
        }),
        shadow: theme.container_shadow,
        snap: theme.snap,
    }
}

pub fn transparent_content_container(theme: &Theme) -> Style {
    Style {
        text_color: Some(theme.text_color),
        background: Some(Color::TRANSPARENT.into()),
        border: theme.inset_content_border.clone().unwrap_or_else(|| {
            theme
                .inset_border
                .clone()
                .unwrap_or_else(|| theme.default_border.clone())
        }),
        shadow: theme.container_shadow,
        snap: theme.snap,
    }
}
