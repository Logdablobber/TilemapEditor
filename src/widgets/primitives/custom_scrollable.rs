use std::time::{ Duration, Instant };

use iced::{
    Background,
    Color,
    Element,
    Event,
    Length,
    Padding,
    Pixels,
    Point,
    Radians,
    Rectangle,
    Shadow,
    Size,
    Vector,
    advanced::{
        Clipboard,
        InputMethod,
        Layout,
        Overlay,
        Shell,
        Text,
        Widget,
        image,
        layout,
        overlay,
        renderer,
        svg,
        text,
        widget::{ self, Operation, Tree, operation, tree },
    },
    alignment,
    border,
    keyboard,
    mouse::{ self, Button },
    touch,
    widget::{ button, canvas, operation::{ AbsoluteOffset, RelativeOffset }, scrollable },
    window,
};

use crate::{
    brush::tile_brush::DynamicIcon,
    log,
    theme::Theme,
    widgets::primitives::{
        custom_container::{ self, DynamicBackground, DynamicBorder },
        default_button::{ self },
    },
};

pub fn custom_scrollable<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    theme: &Theme
)
    -> CustomScrollable<'a, Message, Theme, Renderer>
    where
        Renderer: text::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: Catalog + default_button::Catalog
{
    let size = theme.get_scrollbar_size();

    CustomScrollable::new(content)
        .direction(
            Direction::Vertical(
                Scrollbar::new()
                    .width(size.scrollbar_size)
                    .margin(0)
                    .scroller_width(size.scroller_size)
            )
        )
        .scroll_button_size(size.button_size)
        .width(Length::Fill)
        .height(Length::Fill)
}

pub struct CustomScrollable<'a, Message, Theme, Renderer>
    where
        Renderer: text::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: Catalog + default_button::Catalog {
    id: Option<widget::Id>,
    width: Length,
    height: Length,
    direction: Direction,
    auto_scroll: bool,
    content: Element<'a, Message, Theme, Renderer>,
    on_scroll: Option<Box<dyn (Fn(Viewport) -> Message) + 'a>>,
    last_status: Option<scrollable::Status>,
    scroll_buttons_size: Option<f32>,
    y_step_size: Option<f32>,
    x_step_size: Option<f32>,
    left_button_status: button::Status,
    right_button_status: button::Status,
    top_button_status: button::Status,
    bottom_button_status: button::Status,
    scroll_speed: f32,
    button_scroll_amount: f32,
    class: <Theme as Catalog>::Class<'a>,
    button_class: <Theme as default_button::Catalog>::Class<'a>,
}

impl<'a, Message, Theme, Renderer> CustomScrollable<'a, Message, Theme, Renderer>
    where Renderer: text::Renderer + iced::advanced::graphics::geometry::Renderer, Theme: Catalog
{
    /// Creates a new vertical [`CustomScrollable`].
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self::with_direction(content, Direction::default())
    }

    /// Creates a new [`CustomScrollable`] with the given [`Direction`].
    pub fn with_direction(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        direction: impl Into<Direction>
    ) -> Self {
        (CustomScrollable {
            id: None,
            width: Length::Shrink,
            height: Length::Shrink,
            direction: direction.into(),
            auto_scroll: false,
            content: content.into(),
            on_scroll: None,
            last_status: None,
            x_step_size: None,
            y_step_size: None,
            left_button_status: button::Status::Active,
            right_button_status: button::Status::Active,
            top_button_status: button::Status::Active,
            bottom_button_status: button::Status::Active,
            scroll_buttons_size: None,
            scroll_speed: 60.0,
            button_scroll_amount: 0.6,
            class: <Theme as Catalog>::default(),
            button_class: <Theme as default_button::Catalog>::default(),
        }).enclose()
    }

    fn enclose(mut self) -> Self {
        let size_hint = self.content.as_widget().size_hint();

        if self.direction.horizontal().is_none() {
            self.width = self.width.enclose(size_hint.width);
        }

        if self.direction.vertical().is_none() {
            self.height = self.height.enclose(size_hint.height);
        }

        self
    }

    /// Makes the [`CustomScrollable`] scroll horizontally, with default [`Scrollbar`] settings.
    pub fn horizontal(self) -> Self {
        self.direction(Direction::Horizontal(Scrollbar::default()))
    }

    /// Sets the [`Direction`] of the [`CustomScrollable`].
    pub fn direction(mut self, direction: impl Into<Direction>) -> Self {
        self.direction = direction.into();
        self.enclose()
    }

    /// Sets the [`widget::Id`] of the [`CustomScrollable`].
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the width of the [`CustomScrollable`].
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height of the [`CustomScrollable`].
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets a function to call when the [`CustomScrollable`] is scrolled.
    ///
    /// The function takes the [`Viewport`] of the [`CustomScrollable`]
    pub fn on_scroll(mut self, f: impl (Fn(Viewport) -> Message) + 'a) -> Self {
        self.on_scroll = Some(Box::new(f));
        self
    }

    /// Anchors the vertical [`CustomScrollable`] direction to the top.
    pub fn anchor_top(self) -> Self {
        self.anchor_y(Anchor::Start)
    }

    /// Anchors the vertical [`CustomScrollable`] direction to the bottom.
    pub fn anchor_bottom(self) -> Self {
        self.anchor_y(Anchor::End)
    }

    /// Anchors the horizontal [`CustomScrollable`] direction to the left.
    pub fn anchor_left(self) -> Self {
        self.anchor_x(Anchor::Start)
    }

    /// Anchors the horizontal [`CustomScrollable`] direction to the right.
    pub fn anchor_right(self) -> Self {
        self.anchor_x(Anchor::End)
    }

    /// Sets the [`Anchor`] of the horizontal direction of the [`CustomScrollable`], if applicable.
    pub fn anchor_x(mut self, alignment: Anchor) -> Self {
        match &mut self.direction {
            Direction::Horizontal(horizontal) | Direction::Both { horizontal, .. } => {
                horizontal.alignment = alignment;
            }
            Direction::Vertical { .. } => {}
        }

        self
    }

    /// Sets the [`Anchor`] of the vertical direction of the [`CustomScrollable`], if applicable.
    pub fn anchor_y(mut self, alignment: Anchor) -> Self {
        match &mut self.direction {
            Direction::Vertical(vertical) | Direction::Both { vertical, .. } => {
                vertical.alignment = alignment;
            }
            Direction::Horizontal { .. } => {}
        }

        self
    }

    /// Embeds the [`CustomScrollable`] into the [`CustomScrollable`], instead of floating on top of the
    /// content.
    ///
    /// The `spacing` provided will be used as space between the [`CustomScrollable`] and the contents
    /// of the [`CustomScrollable`].
    pub fn spacing(mut self, new_spacing: impl Into<Pixels>) -> Self {
        match &mut self.direction {
            Direction::Horizontal(scrollbar) | Direction::Vertical(scrollbar) => {
                scrollbar.spacing = Some(new_spacing.into().0);
            }
            Direction::Both { .. } => {}
        }

        self
    }

    /// Sets whether the user should be allowed to auto-scroll the [`CustomScrollable`]
    /// with the middle mouse button.
    ///
    /// By default, it is disabled.
    pub fn auto_scroll(mut self, auto_scroll: bool) -> Self {
        self.auto_scroll = auto_scroll;
        self
    }

    pub fn class(mut self, class: impl Into<<Theme as Catalog>::Class<'a>>) -> Self {
        self.class = class.into();
        self
    }

    pub fn button_class(
        mut self,
        class: impl Into<<Theme as default_button::Catalog>::Class<'a>>
    ) -> Self {
        self.button_class = class.into();
        self
    }

    /// Sets the size of the [`ScrollButtons`] for the [`CustomScrollable`]
    ///	along the major axis of the [`Rail`].
    ///
    /// If this value is [`None`], the [`ScrollButtons`] will be disabled.
    ///
    /// By default, they are disabled
    pub fn scroll_button_size(mut self, size: Option<f32>) -> Self {
        self.scroll_buttons_size = size;
        self
    }

    /// Sets the horizontal step size of the [`CustomScrollable`]
    ///
    /// By default, it is disabled and scrolling is smooth
    pub fn x_step_size(mut self, size: f32) -> Self {
        self.x_step_size = Some(size);
        self
    }

    /// Sets the vertical step size of the [`CustomScrollable`]
    ///
    /// By default, it is disabled and scrolling is smooth
    pub fn y_step_size(mut self, size: f32) -> Self {
        self.y_step_size = Some(size);
        self
    }
}

/// The direction of [`CustomScrollable`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    /// Vertical scrolling
    Vertical(Scrollbar),
    /// Horizontal scrolling
    Horizontal(Scrollbar),
    /// Both vertical and horizontal scrolling
    Both {
        /// The properties of the vertical scrollbar.
        vertical: Scrollbar,
        /// The properties of the horizontal scrollbar.
        horizontal: Scrollbar,
    },
}

impl Direction {
    /// Returns the horizontal [`Scrollbar`], if any.
    pub fn horizontal(&self) -> Option<&Scrollbar> {
        match self {
            Self::Horizontal(scrollbar) => Some(scrollbar),
            Self::Both { horizontal, .. } => Some(horizontal),
            Self::Vertical(_) => None,
        }
    }

    /// Returns the vertical [`Scrollbar`], if any.
    pub fn vertical(&self) -> Option<&Scrollbar> {
        match self {
            Self::Vertical(scrollbar) => Some(scrollbar),
            Self::Both { vertical, .. } => Some(vertical),
            Self::Horizontal(_) => None,
        }
    }

    fn align(&self, delta: Vector) -> Vector {
        let horizontal_alignment = self
            .horizontal()
            .map(|p| p.alignment)
            .unwrap_or_default();

        let vertical_alignment = self
            .vertical()
            .map(|p| p.alignment)
            .unwrap_or_default();

        let align = |alignment: Anchor, delta: f32| {
            match alignment {
                Anchor::Start => delta,
                Anchor::End => -delta,
            }
        };

        Vector::new(align(horizontal_alignment, delta.x), align(vertical_alignment, delta.y))
    }
}

impl Default for Direction {
    fn default() -> Self {
        Self::Vertical(Scrollbar::default())
    }
}

/// A scrollbar within a [`CustomScrollable`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scrollbar {
    width: f32,
    margin: f32,
    scroller_width: f32,
    alignment: Anchor,
    spacing: Option<f32>,
}

impl Default for Scrollbar {
    fn default() -> Self {
        Self {
            width: 10.0,
            margin: 0.0,
            scroller_width: 10.0,
            alignment: Anchor::Start,
            spacing: None,
        }
    }
}

impl Scrollbar {
    /// Creates new [`Scrollbar`] for use in a [`CustomScrollable`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a [`Scrollbar`] with zero width to allow a [`CustomScrollable`] to scroll without a visible
    /// scroller.
    pub fn hidden() -> Self {
        Self::default().width(0).scroller_width(0)
    }

    /// Sets the scrollbar width of the [`Scrollbar`] .
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into().0.max(0.0);
        self
    }

    /// Sets the scrollbar margin of the [`Scrollbar`] .
    pub fn margin(mut self, margin: impl Into<Pixels>) -> Self {
        self.margin = margin.into().0;
        self
    }

    /// Sets the scroller width of the [`Scrollbar`] .
    pub fn scroller_width(mut self, scroller_width: impl Into<Pixels>) -> Self {
        self.scroller_width = scroller_width.into().0.max(0.0);
        self
    }

    /// Sets the [`Anchor`] of the [`Scrollbar`] .
    pub fn anchor(mut self, alignment: Anchor) -> Self {
        self.alignment = alignment;
        self
    }

    /// Sets whether the [`Scrollbar`] should be embedded in the [`CustomScrollable`], using
    /// the given spacing between itself and the contents.
    ///
    /// An embedded [`Scrollbar`] will always be displayed, will take layout space,
    /// and will not float over the contents.
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.spacing = Some(spacing.into().0);
        self
    }
}

/// The anchor of the scroller of the [`CustomScrollable`] relative to its [`Viewport`]
/// on a given axis.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Anchor {
    /// Scroller is anchor to the start of the [`Viewport`].
    #[default]
    Start,
    /// Content is aligned to the end of the [`Viewport`].
    End,
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for CustomScrollable<'_, Message, Theme, Renderer>
    where Renderer: text::Renderer + iced::advanced::graphics::geometry::Renderer, Theme: Catalog
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        let mut layout = |right_padding, bottom_padding| {
            layout::padded(
                limits,
                self.width,
                self.height,
                Padding {
                    right: right_padding,
                    bottom: bottom_padding,
                    ..Padding::ZERO
                },
                |limits| {
                    let is_horizontal = self.direction.horizontal().is_some();
                    let is_vertical = self.direction.vertical().is_some();

                    let child_limits = layout::Limits::with_compression(
                        limits.min(),
                        Size::new(
                            if is_horizontal {
                                f32::INFINITY
                            } else {
                                limits.max().width
                            },
                            if is_vertical {
                                f32::INFINITY
                            } else {
                                limits.max().height
                            }
                        ),
                        Size::new(is_horizontal, is_vertical)
                    );

                    self.content
                        .as_widget_mut()
                        .layout(&mut tree.children[0], renderer, &child_limits)
                }
            )
        };

        // TODO: implement padding for Both mode
        match self.direction {
            | Direction::Vertical(Scrollbar { width, margin, spacing, .. })
            | Direction::Horizontal(Scrollbar { width, margin, spacing, .. }) => {
                let is_vertical = matches!(self.direction, Direction::Vertical(_));

                let padding = width + margin * 2.0 + spacing.unwrap_or_default();
                let state = tree.state.downcast_mut::<State>();

                let status_quo = layout(
                    if is_vertical && state.is_scrollbar_visible {
                        padding
                    } else {
                        0.0
                    },
                    if !is_vertical && state.is_scrollbar_visible {
                        padding
                    } else {
                        0.0
                    }
                );

                let is_scrollbar_visible = if is_vertical {
                    status_quo.children()[0].size().height > status_quo.size().height
                } else {
                    status_quo.children()[0].size().width > status_quo.size().width
                };

                if state.is_scrollbar_visible == is_scrollbar_visible {
                    status_quo
                } else {
                    log!("Scrollbar status quo has changed");
                    state.is_scrollbar_visible = is_scrollbar_visible;

                    layout(
                        if is_vertical && state.is_scrollbar_visible {
                            padding
                        } else {
                            0.0
                        },
                        if !is_vertical && state.is_scrollbar_visible {
                            padding
                        } else {
                            0.0
                        }
                    )
                }
            }
            _ => layout(0.0, 0.0),
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation
    ) {
        let state = tree.state.downcast_mut::<State>();

        let bounds = layout.bounds();
        let content_layout = layout.children().next().unwrap();
        let content_bounds = content_layout.bounds();
        let translation = state.translation(
            self.direction,
            bounds,
            content_bounds,
            self.x_step_size,
            self.y_step_size
        );

        operation.scrollable(self.id.as_ref(), bounds, content_bounds, translation, state);

        operation.traverse(
            &mut (|operation| {
                self.content
                    .as_widget_mut()
                    .operate(
                        &mut tree.children[0],
                        layout.children().next().unwrap(),
                        renderer,
                        operation
                    );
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
        _viewport: &Rectangle
    ) {
        const AUTOSCROLL_DEADZONE: f32 = 20.0;
        const AUTOSCROLL_SMOOTHNESS: f32 = 1.5;

        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        let cursor_over_scrollable = cursor.position_over(bounds);

        let content = layout.children().next().unwrap();
        let content_bounds = content.bounds();

        let scrollbars = Scrollbars::new(
            state,
            self.direction,
            bounds,
            content_bounds,
            self.scroll_buttons_size
        );

        let (mouse_over_y_scrollbar, mouse_over_x_scrollbar) = scrollbars.is_mouse_over(cursor);

        let last_offsets = (state.offset_x, state.offset_y);

        if let Some(last_scrolled) = state.last_scrolled {
            let clear_transaction = match event {
                Event::Mouse(
                    | mouse::Event::ButtonPressed(_)
                    | mouse::Event::ButtonReleased(_)
                    | mouse::Event::CursorLeft,
                ) => true,
                Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                    last_scrolled.elapsed() > Duration::from_millis(100)
                }
                _ => last_scrolled.elapsed() > Duration::from_millis(1500),
            };

            if clear_transaction {
                state.last_scrolled = None;
                state.drop(bounds, content_bounds, self.x_step_size, self.y_step_size);
            }
        }

        let mut update = || {
            if let Some(scroller_grabbed_at) = state.y_scroller_grabbed_at() {
                match event {
                    | Event::Mouse(mouse::Event::CursorMoved { .. })
                    | Event::Touch(touch::Event::FingerMoved { .. }) => {
                        if let Some(scrollbar) = scrollbars.y {
                            let Some(cursor_position) = cursor.land().position() else {
                                return;
                            };

                            state.scroll_y_to(
                                scrollbar.scroll_percentage_y(scroller_grabbed_at, cursor_position),
                                bounds,
                                content_bounds
                            );

                            let _ = notify_scroll(
                                state,
                                &self.on_scroll,
                                bounds,
                                content_bounds,
                                shell
                            );

                            shell.capture_event();
                        }
                    }

                    | Event::Mouse(mouse::Event::ButtonReleased(Button::Left))
                    | Event::Touch(touch::Event::FingerLifted { .. }) => {
                        if scrollbars.y.is_some() {
                            state.drop(bounds, content_bounds, self.x_step_size, self.y_step_size);

                            shell.capture_event();
                        }
                    }
                    _ => {}
                }
            } else if mouse_over_y_scrollbar {
                match event {
                    | Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerPressed { .. }) => {
                        let Some(cursor_position) = cursor.position() else {
                            return;
                        };

                        if
                            let (Some(scroller_grabbed_at), Some(scrollbar)) = (
                                scrollbars.grab_y_scroller(cursor_position),
                                scrollbars.y,
                            )
                        {
                            state.scroll_y_to(
                                scrollbar.scroll_percentage_y(scroller_grabbed_at, cursor_position),
                                bounds,
                                content_bounds
                            );

                            state.interaction = Interaction::YScrollerGrabbed(scroller_grabbed_at);

                            let _ = notify_scroll(
                                state,
                                &self.on_scroll,
                                bounds,
                                content_bounds,
                                shell
                            );
                        }

                        shell.capture_event();
                    }
                    _ => {}
                }
                // Update scroll buttons
            } else if let Some(buttons_size) = self.scroll_buttons_size {
                match event {
                    | Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerPressed { .. }) => {
                        let Some(cursor_position) = cursor.position() else {
                            return;
                        };

                        if let Some(x) = &scrollbars.x {
                            let left_button = Rectangle::new(
                                Point::new(x.bounds.x - buttons_size, x.bounds.y),
                                Size::new(buttons_size, x.bounds.height)
                            );

                            if left_button.contains(cursor_position) {
                                self.left_button_status = button::Status::Pressed;
                                state.mouse_down = true;
                                shell.capture_event();
                                return;
                            }

                            let right_button = Rectangle::new(
                                Point::new(x.bounds.x + x.bounds.width, x.bounds.y),
                                left_button.size()
                            );

                            if right_button.contains(cursor_position) {
                                self.right_button_status = button::Status::Pressed;
                                state.mouse_down = true;
                                shell.capture_event();
                                return;
                            }
                        }

                        if let Some(y) = &scrollbars.y {
                            let top_button = Rectangle::new(
                                Point::new(y.bounds.x, y.bounds.y - buttons_size),
                                Size::new(y.bounds.width, buttons_size)
                            );

                            if top_button.contains(cursor_position) {
                                self.top_button_status = button::Status::Pressed;
                                state.mouse_down = true;
                                shell.capture_event();
                                shell.request_redraw();
                                return;
                            }

                            let bottom_button = Rectangle::new(
                                Point::new(y.bounds.x, y.bounds.y + y.bounds.height),
                                top_button.size()
                            );

                            if bottom_button.contains(cursor_position) {
                                self.bottom_button_status = button::Status::Pressed;
                                state.mouse_down = true;
                                shell.capture_event();
                                shell.request_redraw();
                                return;
                            }
                        }
                    }

                    | Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerLifted { .. }) => {
                        let Some(cursor_position) = cursor.position() else {
                            return;
                        };

                        state.mouse_down = false;

                        if let Some(x) = &scrollbars.x {
                            let left_button = Rectangle::new(
                                Point::new(x.bounds.x - buttons_size, x.bounds.y),
                                Size::new(buttons_size, x.bounds.height)
                            );

                            if left_button.contains(cursor_position) {
                                self.left_button_status = button::Status::Hovered;
                                state.scroll(
                                    Vector::new(
                                        -self.x_step_size.unwrap_or(
                                            self.scroll_speed * self.button_scroll_amount
                                        ),
                                        0.0
                                    ),
                                    bounds,
                                    content_bounds
                                );
                                let _ = notify_scroll(
                                    state,
                                    &self.on_scroll,
                                    bounds,
                                    content_bounds,
                                    shell
                                );
                                state.drop(
                                    bounds,
                                    content_bounds,
                                    self.x_step_size,
                                    self.y_step_size
                                );
                                shell.capture_event();
                                shell.request_redraw();
                                return;
                            }

                            let right_button = Rectangle::new(
                                Point::new(x.bounds.x + x.bounds.width, x.bounds.y),
                                left_button.size()
                            );

                            if right_button.contains(cursor_position) {
                                self.right_button_status = button::Status::Hovered;
                                state.scroll(
                                    Vector::new(
                                        self.x_step_size.unwrap_or(
                                            self.scroll_speed * self.button_scroll_amount
                                        ),
                                        0.0
                                    ),
                                    bounds,
                                    content_bounds
                                );
                                let _ = notify_scroll(
                                    state,
                                    &self.on_scroll,
                                    bounds,
                                    content_bounds,
                                    shell
                                );

                                state.drop(
                                    bounds,
                                    content_bounds,
                                    self.x_step_size,
                                    self.y_step_size
                                );
                                shell.capture_event();
                                shell.request_redraw();
                                return;
                            }
                        }

                        if let Some(y) = &scrollbars.y {
                            let top_button = Rectangle::new(
                                Point::new(y.bounds.x, y.bounds.y - buttons_size),
                                Size::new(y.bounds.width, buttons_size)
                            );

                            if top_button.contains(cursor_position) {
                                self.top_button_status = button::Status::Hovered;
                                state.scroll(
                                    Vector::new(
                                        0.0,
                                        -self.y_step_size.unwrap_or(
                                            self.scroll_speed * self.button_scroll_amount
                                        )
                                    ),
                                    bounds,
                                    content_bounds
                                );

                                let _ = notify_scroll(
                                    state,
                                    &self.on_scroll,
                                    bounds,
                                    content_bounds,
                                    shell
                                );

                                state.drop(
                                    bounds,
                                    content_bounds,
                                    self.x_step_size,
                                    self.y_step_size
                                );
                                shell.capture_event();
                                shell.request_redraw();
                                return;
                            }

                            let bottom_button = Rectangle::new(
                                Point::new(y.bounds.x, y.bounds.y + y.bounds.height),
                                top_button.size()
                            );

                            if bottom_button.contains(cursor_position) {
                                self.bottom_button_status = button::Status::Hovered;
                                state.scroll(
                                    Vector::new(
                                        0.0,
                                        self.y_step_size.unwrap_or(
                                            self.scroll_speed * self.button_scroll_amount
                                        )
                                    ),
                                    bounds,
                                    content_bounds
                                );

                                let _ = notify_scroll(
                                    state,
                                    &self.on_scroll,
                                    bounds,
                                    content_bounds,
                                    shell
                                );

                                state.drop(
                                    bounds,
                                    content_bounds,
                                    self.x_step_size,
                                    self.y_step_size
                                );
                                shell.capture_event();
                                shell.request_redraw();
                                return;
                            }
                        }
                    }
                    | Event::Mouse(mouse::Event::CursorMoved { .. })
                    | Event::Touch(touch::Event::FingerMoved { .. }) => {
                        let Some(cursor_position) = cursor.position() else {
                            return;
                        };

                        if let Some(x) = &scrollbars.x {
                            let left_button = Rectangle::new(
                                Point::new(x.bounds.x - buttons_size, x.bounds.y),
                                Size::new(buttons_size, x.bounds.height)
                            );

                            if left_button.contains(cursor_position) {
                                self.left_button_status = if state.mouse_down {
                                    button::Status::Pressed
                                } else {
                                    button::Status::Hovered
                                };
                                shell.capture_event();
                                shell.request_redraw();
                                return;
                            }

                            let right_button = Rectangle::new(
                                Point::new(x.bounds.x + x.bounds.width, x.bounds.y),
                                left_button.size()
                            );

                            if right_button.contains(cursor_position) {
                                self.right_button_status = if state.mouse_down {
                                    button::Status::Pressed
                                } else {
                                    button::Status::Hovered
                                };
                                shell.capture_event();
                                shell.request_redraw();
                                return;
                            }
                        }

                        if let Some(y) = &scrollbars.y {
                            let top_button = Rectangle::new(
                                Point::new(y.bounds.x, y.bounds.y - buttons_size),
                                Size::new(y.bounds.width, buttons_size)
                            );

                            if top_button.contains(cursor_position) {
                                self.top_button_status = if state.mouse_down {
                                    button::Status::Pressed
                                } else {
                                    button::Status::Hovered
                                };
                                shell.capture_event();
                                shell.request_redraw();
                                return;
                            }

                            let bottom_button = Rectangle::new(
                                Point::new(y.bounds.x, y.bounds.y + y.bounds.height),
                                top_button.size()
                            );

                            if bottom_button.contains(cursor_position) {
                                self.bottom_button_status = if state.mouse_down {
                                    button::Status::Pressed
                                } else {
                                    button::Status::Hovered
                                };
                                shell.capture_event();
                                shell.request_redraw();
                                return;
                            }
                        }
                    }
                    _ => {}
                }
            }

            if let Some(scroller_grabbed_at) = state.x_scroller_grabbed_at() {
                match event {
                    | Event::Mouse(mouse::Event::CursorMoved { .. })
                    | Event::Touch(touch::Event::FingerMoved { .. }) => {
                        let Some(cursor_position) = cursor.land().position() else {
                            return;
                        };

                        if let Some(scrollbar) = scrollbars.x {
                            state.scroll_x_to(
                                scrollbar.scroll_percentage_x(scroller_grabbed_at, cursor_position),
                                bounds,
                                content_bounds
                            );

                            let _ = notify_scroll(
                                state,
                                &self.on_scroll,
                                bounds,
                                content_bounds,
                                shell
                            );
                        }

                        shell.capture_event();
                    }

                    | Event::Mouse(mouse::Event::ButtonReleased(Button::Left))
                    | Event::Touch(touch::Event::FingerLifted { .. }) => {
                        if scrollbars.x.is_some() {
                            state.drop(bounds, content_bounds, self.x_step_size, self.y_step_size);

                            shell.capture_event();
                        }
                    }
                    _ => {}
                }
            } else if mouse_over_x_scrollbar {
                match event {
                    | Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerPressed { .. }) => {
                        let Some(cursor_position) = cursor.position() else {
                            return;
                        };

                        if
                            let (Some(scroller_grabbed_at), Some(scrollbar)) = (
                                scrollbars.grab_x_scroller(cursor_position),
                                scrollbars.x,
                            )
                        {
                            state.scroll_x_to(
                                scrollbar.scroll_percentage_x(scroller_grabbed_at, cursor_position),
                                bounds,
                                content_bounds
                            );

                            state.interaction = Interaction::XScrollerGrabbed(scroller_grabbed_at);

                            let _ = notify_scroll(
                                state,
                                &self.on_scroll,
                                bounds,
                                content_bounds,
                                shell
                            );

                            shell.capture_event();
                        }
                    }

                    | Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerLifted { .. }) => {
                        if scrollbars.x.is_some() {
                            state.drop(bounds, content_bounds, self.x_step_size, self.y_step_size);

                            let _ = notify_scroll(
                                state,
                                &self.on_scroll,
                                bounds,
                                content_bounds,
                                shell
                            );

                            shell.capture_event();
                        }
                    }
                    _ => {}
                }
            }

            if
                matches!(state.interaction, Interaction::AutoScrolling { .. }) &&
                matches!(
                    event,
                    Event::Mouse(
                        mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. }
                    ) |
                        Event::Touch(_) |
                        Event::Keyboard(_)
                )
            {
                state.interaction = Interaction::None;
                shell.capture_event();
                shell.invalidate_layout();
                shell.request_redraw();
                return;
            }

            if
                state.last_scrolled.is_none() ||
                !matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }))
            {
                let translation = state.translation(
                    self.direction,
                    bounds,
                    content_bounds,
                    self.x_step_size,
                    self.y_step_size
                );

                let cursor = match cursor_over_scrollable {
                    Some(cursor_position) if !(mouse_over_x_scrollbar || mouse_over_y_scrollbar) => {
                        mouse::Cursor::Available(cursor_position + translation)
                    }
                    _ => cursor.levitate() + translation,
                };

                let had_input_method = shell.input_method().is_enabled();

                self.content.as_widget_mut().update(
                    &mut tree.children[0],
                    event,
                    content,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    &(Rectangle {
                        y: bounds.y + translation.y,
                        x: bounds.x + translation.x,
                        ..bounds
                    })
                );

                if
                    !had_input_method &&
                    let InputMethod::Enabled { cursor, .. } = shell.input_method_mut()
                {
                    *cursor = *cursor - translation;
                }
            }

            if
                matches!(
                    event,
                    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) |
                        Event::Touch(
                            touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }
                        )
                )
            {
                state.interaction = Interaction::None;
                return;
            }

            if shell.is_event_captured() {
                return;
            }

            match event {
                Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                    if cursor_over_scrollable.is_none() {
                        return;
                    }

                    let delta = match *delta {
                        mouse::ScrollDelta::Lines { x, y } => {
                            let is_shift_pressed = state.keyboard_modifiers.shift();

                            // macOS automatically inverts the axes when Shift is pressed
                            let (x, y) = if cfg!(target_os = "macos") && is_shift_pressed {
                                (y, x)
                            } else {
                                (x, y)
                            };

                            let movement = if !is_shift_pressed {
                                Vector::new(x, y)
                            } else {
                                Vector::new(y, x)
                            };

                            // TODO: Configurable speed/friction (?)
                            -movement * self.scroll_speed
                        }
                        mouse::ScrollDelta::Pixels { x, y } => -Vector::new(x, y),
                    };

                    state.scroll(self.direction.align(delta), bounds, content_bounds);

                    let has_scrolled = notify_scroll(
                        state,
                        &self.on_scroll,
                        bounds,
                        content_bounds,
                        shell
                    );

                    let in_transaction = state.last_scrolled.is_some();

                    if has_scrolled || in_transaction {
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Middle)) if
                    self.auto_scroll &&
                    matches!(state.interaction, Interaction::None)
                => {
                    let Some(origin) = cursor_over_scrollable else {
                        return;
                    };

                    state.interaction = Interaction::AutoScrolling {
                        origin,
                        current: origin,
                        last_frame: None,
                    };

                    shell.capture_event();
                    shell.invalidate_layout();
                    shell.request_redraw();
                }
                Event::Touch(event) if
                    matches!(state.interaction, Interaction::TouchScrolling(_)) ||
                    (!mouse_over_y_scrollbar && !mouse_over_x_scrollbar)
                => {
                    match event {
                        touch::Event::FingerPressed { .. } => {
                            let Some(position) = cursor_over_scrollable else {
                                return;
                            };

                            state.interaction = Interaction::TouchScrolling(position);
                        }
                        touch::Event::FingerMoved { .. } => {
                            let Interaction::TouchScrolling(scroll_box_touched_at) =
                                state.interaction else {
                                return;
                            };

                            let Some(cursor_position) = cursor.position() else {
                                return;
                            };

                            let delta = Vector::new(
                                scroll_box_touched_at.x - cursor_position.x,
                                scroll_box_touched_at.y - cursor_position.y
                            );

                            state.scroll(self.direction.align(delta), bounds, content_bounds);

                            state.interaction = Interaction::TouchScrolling(cursor_position);

                            // TODO: bubble up touch movements if not consumed.
                            let _ = notify_scroll(
                                state,
                                &self.on_scroll,
                                bounds,
                                content_bounds,
                                shell
                            );
                        }
                        _ => {}
                    }

                    shell.capture_event();
                }
                Event::Mouse(mouse::Event::CursorMoved { position }) => {
                    if
                        let Interaction::AutoScrolling { origin, last_frame, .. } =
                            state.interaction
                    {
                        let delta = *position - origin;

                        state.interaction = Interaction::AutoScrolling {
                            origin,
                            current: *position,
                            last_frame,
                        };

                        if
                            (delta.x.abs() >= AUTOSCROLL_DEADZONE ||
                                delta.y.abs() >= AUTOSCROLL_DEADZONE) &&
                            last_frame.is_none()
                        {
                            shell.request_redraw();
                        }
                    }
                }
                Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                    state.keyboard_modifiers = *modifiers;
                }
                Event::Window(window::Event::RedrawRequested(now)) => {
                    if
                        let Interaction::AutoScrolling { origin, current, last_frame } =
                            state.interaction
                    {
                        if last_frame == Some(*now) {
                            shell.request_redraw();
                            return;
                        }

                        state.interaction = Interaction::AutoScrolling {
                            origin,
                            current,
                            last_frame: None,
                        };

                        let mut delta = current - origin;

                        if delta.x.abs() < AUTOSCROLL_DEADZONE {
                            delta.x = 0.0;
                        }

                        if delta.y.abs() < AUTOSCROLL_DEADZONE {
                            delta.y = 0.0;
                        }

                        if delta.x != 0.0 || delta.y != 0.0 {
                            let time_delta = if let Some(last_frame) = last_frame {
                                *now - last_frame
                            } else {
                                Duration::ZERO
                            };

                            let scroll_factor = time_delta.as_secs_f32();

                            state.scroll(
                                self.direction.align(
                                    Vector::new(
                                        delta.x.signum() *
                                            delta.x.abs().powf(AUTOSCROLL_SMOOTHNESS) *
                                            scroll_factor,
                                        delta.y.signum() *
                                            delta.y.abs().powf(AUTOSCROLL_SMOOTHNESS) *
                                            scroll_factor
                                    )
                                ),
                                bounds,
                                content_bounds
                            );

                            let has_scrolled = notify_scroll(
                                state,
                                &self.on_scroll,
                                bounds,
                                content_bounds,
                                shell
                            );

                            if has_scrolled || time_delta.is_zero() {
                                state.interaction = Interaction::AutoScrolling {
                                    origin,
                                    current,
                                    last_frame: Some(*now),
                                };

                                shell.request_redraw();
                            }

                            return;
                        }
                    }

                    let _ = notify_viewport(state, &self.on_scroll, bounds, content_bounds, shell);
                }
                _ => {}
            }
        };

        update();

        let status = if state.scrollers_grabbed() {
            scrollable::Status::Dragged {
                is_horizontal_scrollbar_dragged: state.x_scroller_grabbed_at().is_some(),
                is_vertical_scrollbar_dragged: state.y_scroller_grabbed_at().is_some(),
                is_horizontal_scrollbar_disabled: scrollbars.is_x_disabled(),
                is_vertical_scrollbar_disabled: scrollbars.is_y_disabled(),
            }
        } else if cursor_over_scrollable.is_some() {
            scrollable::Status::Hovered {
                is_horizontal_scrollbar_hovered: mouse_over_x_scrollbar,
                is_vertical_scrollbar_hovered: mouse_over_y_scrollbar,
                is_horizontal_scrollbar_disabled: scrollbars.is_x_disabled(),
                is_vertical_scrollbar_disabled: scrollbars.is_y_disabled(),
            }
        } else {
            scrollable::Status::Active {
                is_horizontal_scrollbar_disabled: scrollbars.is_x_disabled(),
                is_vertical_scrollbar_disabled: scrollbars.is_y_disabled(),
            }
        };

        if let Event::Window(window::Event::RedrawRequested(_now)) = event {
            self.last_status = Some(status);
        }

        if
            last_offsets != (state.offset_x, state.offset_y) ||
            self.last_status.is_some_and(|last_status| last_status != status)
        {
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        defaults: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle
    ) {
        let state = tree.state.downcast_ref::<State>();

        let bounds = layout.bounds();
        let content_layout = layout.children().next().unwrap();
        let content_bounds = content_layout.bounds();

        let Some(visible_bounds) = bounds.intersection(viewport) else {
            return;
        };

        let scrollbars = Scrollbars::new(
            state,
            self.direction,
            bounds,
            content_bounds,
            self.scroll_buttons_size
        );

        let cursor_over_scrollable = cursor.position_over(bounds);
        let (mouse_over_y_scrollbar, mouse_over_x_scrollbar) = scrollbars.is_mouse_over(cursor);

        let translation = state.translation(
            self.direction,
            bounds,
            content_bounds,
            self.x_step_size,
            self.y_step_size
        );

        let cursor = match cursor_over_scrollable {
            Some(cursor_position) if !(mouse_over_x_scrollbar || mouse_over_y_scrollbar) => {
                mouse::Cursor::Available(cursor_position + translation)
            }
            _ => mouse::Cursor::Unavailable,
        };

        // Draw inner content
        if scrollbars.active() {
            renderer.with_layer(visible_bounds, |renderer| {
                renderer.with_translation(Vector::new(-translation.x, -translation.y), |renderer| {
                    self.content.as_widget().draw(
                        &tree.children[0],
                        renderer,
                        theme,
                        defaults,
                        content_layout,
                        cursor,
                        &(Rectangle {
                            y: visible_bounds.y + translation.y,
                            x: visible_bounds.x + translation.x,
                            ..visible_bounds
                        })
                    );
                });
            });

            let style = Catalog::style(
                theme,
                &self.class,
                self.last_status.unwrap_or(scrollable::Status::Active {
                    is_horizontal_scrollbar_disabled: false,
                    is_vertical_scrollbar_disabled: false,
                })
            );

            let draw_scrollbar = |
                renderer: &mut Renderer,
                style: Rail,
                scrollbar: &internals::Scrollbar,
                horizontal: bool
            | {
                if
                    scrollbar.bounds.width > 0.0 &&
                    scrollbar.bounds.height > 0.0 &&
                    (style.background.is_some() || style.border != DynamicBorder::None)
                {
                    let _ = custom_container::draw_borders(
                        renderer,
                        viewport,
                        &scrollbar.bounds,
                        &(custom_container::Style {
                            text_color: None,
                            background: style.background.clone(),
                            border: style.border.clone(),
                            shadow: style.shadow,
                            snap: style.snap,
                        })
                    );
                }

                if
                    let Some(scroller) = scrollbar.scroller &&
                    scroller.bounds.width > 0.0 &&
                    scroller.bounds.height > 0.0 &&
                    (style.scroller.background != Background::Color(Color::TRANSPARENT) ||
                        style.scroller.border != DynamicBorder::None)
                {
                    let _ = custom_container::draw_borders(
                        renderer,
                        viewport,
                        &scroller.bounds,
                        &(custom_container::Style {
                            text_color: None,
                            background: Some(style.scroller.background.clone()),
                            border: style.scroller.border.clone(),
                            shadow: style.scroller.shadow,
                            snap: style.scroller.snap,
                        })
                    );
                }

                if
                    let Some(buttons) = style.scroll_buttons &&
                    let Some(button_size) = self.scroll_buttons_size
                {
                    let (start_bounds, end_bounds, start_rotation, start_style, end_style);

                    if horizontal {
                        start_bounds = Rectangle::new(
                            Point::new(scrollbar.bounds.x - button_size, scrollbar.bounds.y),
                            Size::new(button_size, scrollbar.bounds.height)
                        );
                        start_style = default_button::Catalog::style(
                            theme,
                            &self.button_class,
                            self.left_button_status
                        );
                        end_bounds = Rectangle::new(
                            Point::new(
                                scrollbar.bounds.x + scrollbar.bounds.width,
                                scrollbar.bounds.y
                            ),
                            start_bounds.size()
                        );
                        end_style = default_button::Catalog::style(
                            theme,
                            &self.button_class,
                            self.right_button_status
                        );

                        start_rotation = Radians::PI * 0.5;
                    } else {
                        start_bounds = Rectangle::new(
                            Point::new(scrollbar.bounds.x, scrollbar.bounds.y - button_size),
                            Size::new(scrollbar.bounds.width, button_size)
                        );
                        start_style = default_button::Catalog::style(
                            theme,
                            &self.button_class,
                            self.top_button_status
                        );
                        end_bounds = Rectangle::new(
                            Point::new(
                                scrollbar.bounds.x,
                                scrollbar.bounds.y + scrollbar.bounds.height
                            ),
                            start_bounds.size()
                        );
                        end_style = default_button::Catalog::style(
                            theme,
                            &self.button_class,
                            self.bottom_button_status
                        );

                        start_rotation = Radians(0.0);
                    }

                    let _ = custom_container::draw_borders(
                        renderer,
                        viewport,
                        &start_bounds,
                        &(custom_container::Style {
                            background: Some(start_style.background.clone()),
                            text_color: None,
                            border: start_style.border.clone(),
                            shadow: start_style.shadow,
                            snap: start_style.snap,
                        })
                    );
                    let _ = custom_container::draw_borders(
                        renderer,
                        viewport,
                        &end_bounds,
                        &(custom_container::Style {
                            background: Some(end_style.background.clone()),
                            text_color: None,
                            border: end_style.border.clone(),
                            shadow: end_style.shadow,
                            snap: end_style.snap,
                        })
                    );

                    // draw button icons
                    renderer.with_layer(*viewport, |renderer| {
                        match &buttons.scroll_image {
                            DynamicIcon::Image(handle) => {
                                let mut frame = canvas::Frame::with_bounds(renderer, *viewport);

                                frame.draw_image(
                                    start_bounds,
                                    image::Image::new(&handle.handle).rotation(start_rotation)
                                );

                                match &buttons.bottom_image {
                                    Some(DynamicIcon::Image(image)) => {
                                        frame.draw_image(
                                            end_bounds,
                                            image::Image
                                                ::new(&image.handle)
                                                .rotation(start_rotation + Radians::PI)
                                        );
                                    }
                                    Some(DynamicIcon::Svg(svg)) => {
                                        frame.draw_svg(end_bounds, svg::Svg {
                                            handle: svg.clone(),
                                            color: Some(buttons.icon),
                                            rotation: start_rotation,
                                            opacity: 1.0,
                                        });
                                    }
                                    None => {
                                        frame.draw_image(
                                            end_bounds,
                                            image::Image
                                                ::new(&handle.handle)
                                                .rotation(start_rotation + Radians::PI)
                                        );
                                    }
                                }

                                renderer.draw_geometry(frame.into_geometry());
                            }
                            DynamicIcon::Svg(handle) => {
                                let mut frame = canvas::Frame::with_bounds(renderer, bounds);

                                frame.draw_svg(start_bounds, svg::Svg {
                                    handle: handle.clone(),
                                    color: Some(buttons.icon),
                                    rotation: start_rotation,
                                    opacity: 1.0,
                                });

                                match &buttons.bottom_image {
                                    Some(DynamicIcon::Image(image)) => {
                                        frame.draw_image(
                                            end_bounds,
                                            image::Image
                                                ::new(&image.handle)
                                                .rotation(start_rotation + Radians::PI)
                                        );
                                    }
                                    Some(DynamicIcon::Svg(svg)) => {
                                        frame.draw_svg(end_bounds, svg::Svg {
                                            handle: svg.clone(),
                                            color: Some(buttons.icon),
                                            rotation: start_rotation,
                                            opacity: 1.0,
                                        });
                                    }
                                    None => {
                                        frame.draw_svg(end_bounds, svg::Svg {
                                            handle: handle.clone(),
                                            color: Some(buttons.icon),
                                            rotation: start_rotation + Radians::PI,
                                            opacity: 1.0,
                                        });
                                    }
                                }

                                renderer.draw_geometry(frame.into_geometry());
                            }
                        }
                    });
                }
            };

            renderer.with_layer(
                Rectangle {
                    width: (visible_bounds.width + 2.0).min(viewport.width),
                    height: (visible_bounds.height + 2.0).min(viewport.height),
                    ..visible_bounds
                },
                |renderer| {
                    if let Some(scrollbar) = scrollbars.y {
                        draw_scrollbar(renderer, style.vertical_rail, &scrollbar, false);
                    }

                    if let Some(scrollbar) = scrollbars.x {
                        draw_scrollbar(renderer, style.horizontal_rail, &scrollbar, true);
                    }

                    if let (Some(x), Some(y)) = (scrollbars.x, scrollbars.y) {
                        let background = style.gap.or_else(||
                            style.container.background.map(|bg| bg.into())
                        );

                        if let Some(background) = background {
                            custom_container::draw_background(
                                renderer,
                                &background,
                                style.container.shadow,
                                style.container.snap,
                                &(Rectangle {
                                    x: y.bounds.x,
                                    y: x.bounds.y,
                                    width: y.bounds.width,
                                    height: x.bounds.height,
                                }),
                                viewport
                            );
                        }
                    }
                }
            );
        } else {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                defaults,
                content_layout,
                cursor,
                &(Rectangle {
                    x: visible_bounds.x + translation.x,
                    y: visible_bounds.y + translation.y,
                    ..visible_bounds
                })
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        renderer: &Renderer
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let cursor_over_scrollable = cursor.position_over(bounds);

        let content_layout = layout.children().next().unwrap();
        let content_bounds = content_layout.bounds();

        let scrollbars = Scrollbars::new(
            state,
            self.direction,
            bounds,
            content_bounds,
            self.scroll_buttons_size
        );

        let (mouse_over_y_scrollbar, mouse_over_x_scrollbar) = scrollbars.is_mouse_over(cursor);

        if state.scrollers_grabbed() {
            return mouse::Interaction::None;
        }

        let translation = state.translation(
            self.direction,
            bounds,
            content_bounds,
            self.x_step_size,
            self.y_step_size
        );

        let cursor = match cursor_over_scrollable {
            Some(cursor_position) if !(mouse_over_x_scrollbar || mouse_over_y_scrollbar) => {
                mouse::Cursor::Available(cursor_position + translation)
            }
            _ => cursor.levitate() + translation,
        };

        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            content_layout,
            cursor,
            &(Rectangle {
                y: bounds.y + translation.y,
                x: bounds.x + translation.x,
                ..bounds
            }),
            renderer
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let content_layout = layout.children().next().unwrap();
        let content_bounds = content_layout.bounds();
        let visible_bounds = bounds.intersection(viewport).unwrap_or(*viewport);
        let offset = state.translation(
            self.direction,
            bounds,
            content_bounds,
            self.x_step_size,
            self.y_step_size
        );

        let overlay = self.content
            .as_widget_mut()
            .overlay(
                &mut tree.children[0],
                layout.children().next().unwrap(),
                renderer,
                &visible_bounds,
                translation - offset
            );

        let icon = if let Interaction::AutoScrolling { origin, .. } = state.interaction {
            let scrollbars = Scrollbars::new(
                state,
                self.direction,
                bounds,
                content_bounds,
                self.scroll_buttons_size
            );

            Some(
                overlay::Element::new(
                    Box::new(AutoScrollIcon {
                        origin,
                        vertical: scrollbars.y.is_some(),
                        horizontal: scrollbars.x.is_some(),
                        class: &self.class,
                    })
                )
            )
        } else {
            None
        };

        match (overlay, icon) {
            (None, None) => None,
            (None, Some(icon)) => Some(icon),
            (Some(overlay), None) => Some(overlay),
            (Some(overlay), Some(icon)) =>
                Some(
                    overlay::Element::new(
                        Box::new(overlay::Group::with_children(vec![overlay, icon]))
                    )
                ),
        }
    }
}

struct AutoScrollIcon<'a, Class> {
    origin: Point,
    vertical: bool,
    horizontal: bool,
    class: &'a Class,
}

impl<Class> AutoScrollIcon<'_, Class> {
    const SIZE: f32 = 40.0;
    const DOT: f32 = Self::SIZE / 10.0;
    const PADDING: f32 = Self::SIZE / 10.0;
}

impl<Message, Theme, Renderer> Overlay<Message, Theme, Renderer>
    for AutoScrollIcon<'_, <Theme as Catalog>::Class<'_>>
    where Renderer: text::Renderer + iced::advanced::graphics::geometry::Renderer, Theme: Catalog
{
    fn layout(&mut self, _renderer: &Renderer, _bounds: Size) -> layout::Node {
        layout::Node
            ::new(Size::new(Self::SIZE, Self::SIZE))
            .move_to(self.origin - Vector::new(Self::SIZE, Self::SIZE) / 2.0)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor
    ) {
        let bounds = layout.bounds();
        let style = Catalog::style(theme, self.class, scrollable::Status::Active {
            is_horizontal_scrollbar_disabled: false,
            is_vertical_scrollbar_disabled: false,
        }).auto_scroll;

        renderer.with_layer(Rectangle::INFINITE, |renderer| {
            let _ = custom_container::draw_borders(
                renderer,
                &Rectangle::INFINITE,
                &bounds,
                &(custom_container::Style {
                    text_color: None,
                    background: Some(style.background.clone()),
                    border: style.border.clone(),
                    shadow: style.shadow,
                    snap: style.snap,
                })
            );

            // TODO: make this more pixelated for Win95
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle::new(
                        bounds.center() - Vector::new(Self::DOT, Self::DOT) / 2.0,
                        Size::new(Self::DOT, Self::DOT)
                    ),
                    border: border::rounded(bounds.width),
                    snap: false,
                    ..renderer::Quad::default()
                },
                style.icon
            );

            let arrow = Text {
                content: String::new(),
                bounds: bounds.size(),
                size: Pixels::from(12),
                line_height: text::LineHeight::Relative(1.0),
                font: Renderer::ICON_FONT,
                align_x: text::Alignment::Center,
                align_y: alignment::Vertical::Center,
                shaping: text::Shaping::Basic,
                wrapping: text::Wrapping::None,
            };

            if self.vertical {
                renderer.fill_text(
                    Text {
                        content: Renderer::SCROLL_UP_ICON.to_string(),
                        align_y: alignment::Vertical::Top,
                        ..arrow
                    },
                    Point::new(bounds.center_x(), bounds.y + Self::PADDING),
                    style.icon,
                    bounds
                );

                renderer.fill_text(
                    Text {
                        content: Renderer::SCROLL_DOWN_ICON.to_string(),
                        align_y: alignment::Vertical::Bottom,
                        ..arrow
                    },
                    Point::new(bounds.center_x(), bounds.y + bounds.height - Self::PADDING - 0.5),
                    style.icon,
                    bounds
                );
            }

            if self.horizontal {
                renderer.fill_text(
                    Text {
                        content: Renderer::SCROLL_LEFT_ICON.to_string(),
                        align_x: text::Alignment::Left,
                        ..arrow
                    },
                    Point::new(bounds.x + Self::PADDING + 1.0, bounds.center_y() + 1.0),
                    style.icon,
                    bounds
                );

                renderer.fill_text(
                    Text {
                        content: Renderer::SCROLL_RIGHT_ICON.to_string(),
                        align_x: text::Alignment::Right,
                        ..arrow
                    },
                    Point::new(
                        bounds.x + bounds.width - Self::PADDING - 1.0,
                        bounds.center_y() + 1.0
                    ),
                    style.icon,
                    bounds
                );
            }
        });
    }

    fn index(&self) -> f32 {
        f32::MAX
    }
}

impl<'a, Message, Theme, Renderer> From<CustomScrollable<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
    where
        Message: 'a,
        Theme: Catalog + default_button::Catalog + 'a,
        Renderer: 'a +
            text::Renderer +
            iced::advanced::graphics::geometry::Renderer +
            iced::advanced::svg::Renderer +
            iced::advanced::image::Renderer
{
    fn from(
        value: CustomScrollable<'a, Message, Theme, Renderer>
    ) -> Element<'a, Message, Theme, Renderer> {
        Element::new(value)
    }
}

fn notify_scroll<Message>(
    state: &mut State,
    on_scroll: &Option<Box<dyn (Fn(Viewport) -> Message) + '_>>,
    bounds: Rectangle,
    content_bounds: Rectangle,
    shell: &mut Shell<'_, Message>
) -> bool {
    if notify_viewport(state, on_scroll, bounds, content_bounds, shell) {
        state.last_scrolled = Some(Instant::now());

        true
    } else {
        false
    }
}

fn notify_viewport<Message>(
    state: &mut State,
    on_scroll: &Option<Box<dyn (Fn(Viewport) -> Message) + '_>>,
    bounds: Rectangle,
    content_bounds: Rectangle,
    shell: &mut Shell<'_, Message>
) -> bool {
    if content_bounds.width <= bounds.width && content_bounds.height <= bounds.height {
        return false;
    }

    let viewport = Viewport {
        offset_x: state.offset_x,
        offset_y: state.offset_y,
        bounds,
        content_bounds,
    };

    // Don't publish redundant viewports to shell
    if let Some(last_notified) = state.last_notified {
        let last_relative_offset = last_notified.relative_offset();
        let current_relative_offset = viewport.relative_offset();

        let last_absolute_offset = last_notified.absolute_offset();
        let current_absolute_offset = viewport.absolute_offset();

        let unchanged = |a: f32, b: f32|
            (a - b).abs() <= f32::EPSILON || (a.is_nan() && b.is_nan());

        if
            last_notified.bounds == bounds &&
            last_notified.content_bounds == content_bounds &&
            unchanged(last_relative_offset.x, current_relative_offset.x) &&
            unchanged(last_relative_offset.y, current_relative_offset.y) &&
            unchanged(last_absolute_offset.x, current_absolute_offset.x) &&
            unchanged(last_absolute_offset.y, current_absolute_offset.y)
        {
            return false;
        }
    }

    state.last_notified = Some(viewport);

    if let Some(on_scroll) = on_scroll {
        shell.publish(on_scroll(viewport));
    }

    true
}

#[derive(Debug, Clone, Copy)]
struct State {
    offset_y: Offset,
    offset_x: Offset,
    interaction: Interaction,
    keyboard_modifiers: keyboard::Modifiers,
    last_notified: Option<Viewport>,
    last_scrolled: Option<Instant>,
    is_scrollbar_visible: bool,
    mouse_down: bool,
}

#[derive(Debug, Clone, Copy)]
enum Interaction {
    None,
    YScrollerGrabbed(f32),
    XScrollerGrabbed(f32),
    TouchScrolling(Point),
    AutoScrolling {
        origin: Point,
        current: Point,
        last_frame: Option<Instant>,
    },
}

impl Default for State {
    fn default() -> Self {
        Self {
            offset_y: Offset::Absolute(0.0),
            offset_x: Offset::Absolute(0.0),
            interaction: Interaction::None,
            keyboard_modifiers: keyboard::Modifiers::default(),
            last_notified: None,
            last_scrolled: None,
            is_scrollbar_visible: true,
            mouse_down: false,
        }
    }
}

impl operation::Scrollable for State {
    fn snap_to(&mut self, offset: RelativeOffset<Option<f32>>) {
        State::snap_to(self, offset);
    }

    fn scroll_to(&mut self, offset: AbsoluteOffset<Option<f32>>) {
        State::scroll_to(self, offset);
    }

    fn scroll_by(&mut self, offset: AbsoluteOffset, bounds: Rectangle, content_bounds: Rectangle) {
        State::scroll_by(self, offset, bounds, content_bounds);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Offset {
    Absolute(f32),
    Relative(f32),
}

impl Offset {
    fn absolute(self, viewport: f32, content: f32) -> f32 {
        match self {
            Offset::Absolute(absolute) => absolute.min((content - viewport).max(0.0)),
            Offset::Relative(percentage) => ((content - viewport) * percentage).max(0.0),
        }
    }

    fn translation(self, viewport: f32, content: f32, alignment: Anchor) -> f32 {
        let offset = self.absolute(viewport, content);

        match alignment {
            Anchor::Start => offset,
            Anchor::End => ((content - viewport).max(0.0) - offset).max(0.0),
        }
    }
}

/// The current [`Viewport`] of the [`Scrollable`].
#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    offset_x: Offset,
    offset_y: Offset,
    bounds: Rectangle,
    content_bounds: Rectangle,
}

impl Viewport {
    /// Returns the [`AbsoluteOffset`] of the current [`Viewport`].
    pub fn absolute_offset(&self) -> AbsoluteOffset {
        let x = self.offset_x.absolute(self.bounds.width, self.content_bounds.width);
        let y = self.offset_y.absolute(self.bounds.height, self.content_bounds.height);

        AbsoluteOffset { x, y }
    }

    /// Returns the [`AbsoluteOffset`] of the current [`Viewport`], but with its
    /// alignment reversed.
    ///
    /// This method can be useful to switch the alignment of a [`Scrollable`]
    /// while maintaining its scrolling position.
    pub fn absolute_offset_reversed(&self) -> AbsoluteOffset {
        let AbsoluteOffset { x, y } = self.absolute_offset();

        AbsoluteOffset {
            x: (self.content_bounds.width - self.bounds.width).max(0.0) - x,
            y: (self.content_bounds.height - self.bounds.height).max(0.0) - y,
        }
    }

    /// Returns the [`RelativeOffset`] of the current [`Viewport`].
    pub fn relative_offset(&self) -> RelativeOffset {
        let AbsoluteOffset { x, y } = self.absolute_offset();

        let x = x / (self.content_bounds.width - self.bounds.width);
        let y = y / (self.content_bounds.height - self.bounds.height);

        RelativeOffset { x, y }
    }

    /// Returns the bounds of the current [`Viewport`].
    pub fn bounds(&self) -> Rectangle {
        self.bounds
    }

    /// Returns the content bounds of the current [`Viewport`].
    pub fn content_bounds(&self) -> Rectangle {
        self.content_bounds
    }
}

impl State {
    fn new() -> Self {
        State::default()
    }

    fn scroll(&mut self, delta: Vector<f32>, bounds: Rectangle, content_bounds: Rectangle) {
        if bounds.height < content_bounds.height {
            self.offset_y = Offset::Absolute(
                (self.offset_y.absolute(bounds.height, content_bounds.height) + delta.y).clamp(
                    0.0,
                    content_bounds.height - bounds.height
                )
            );
        }

        if bounds.width < content_bounds.width {
            self.offset_x = Offset::Absolute(
                (self.offset_x.absolute(bounds.width, content_bounds.width) + delta.x).clamp(
                    0.0,
                    content_bounds.width - bounds.width
                )
            );
        }
    }

    fn scroll_y_to(&mut self, percentage: f32, bounds: Rectangle, content_bounds: Rectangle) {
        self.offset_y = Offset::Relative(percentage.clamp(0.0, 1.0));
        self.unsnap(bounds, content_bounds);
    }

    fn scroll_x_to(&mut self, percentage: f32, bounds: Rectangle, content_bounds: Rectangle) {
        self.offset_x = Offset::Relative(percentage.clamp(0.0, 1.0));
        self.unsnap(bounds, content_bounds);
    }

    fn snap_to(&mut self, offset: RelativeOffset<Option<f32>>) {
        if let Some(x) = offset.x {
            self.offset_x = Offset::Relative(x.clamp(0.0, 1.0));
        }

        if let Some(y) = offset.y {
            self.offset_y = Offset::Relative(y.clamp(0.0, 1.0));
        }
    }

    fn scroll_to(&mut self, offset: AbsoluteOffset<Option<f32>>) {
        if let Some(x) = offset.x {
            self.offset_x = Offset::Absolute(x.max(0.0));
        }

        if let Some(y) = offset.y {
            self.offset_y = Offset::Absolute(y.max(0.0));
        }
    }

    /// Scroll by the provided [`AbsoluteOffset`].
    fn scroll_by(&mut self, offset: AbsoluteOffset, bounds: Rectangle, content_bounds: Rectangle) {
        self.scroll(Vector::new(offset.x, offset.y), bounds, content_bounds);
    }

    /// Unsnaps the current scroll position, if snapped, given the bounds of the
    /// [`CustomScrollable`] and its contents.
    fn unsnap(&mut self, bounds: Rectangle, content_bounds: Rectangle) {
        self.offset_x = Offset::Absolute(
            self.offset_x.absolute(bounds.width, content_bounds.width)
        );
        self.offset_y = Offset::Absolute(
            self.offset_y.absolute(bounds.height, content_bounds.height)
        );
    }

    /// Snaps to the nearest step size, if it exists
    fn drop(
        &mut self,
        bounds: Rectangle,
        content_bounds: Rectangle,
        x_step_size: Option<f32>,
        y_step_size: Option<f32>
    ) {
        if let Some(x_step) = x_step_size {
            let mut offset = self.offset_x.absolute(bounds.width, content_bounds.width);

            if offset < content_bounds.width - bounds.width {
                offset -= offset % x_step;
            }

            self.offset_x = Offset::Absolute(
                offset.min((content_bounds.width - bounds.width).max(0.0))
            );
        }

        if let Some(y_step) = y_step_size {
            let mut offset = self.offset_y.absolute(bounds.height, content_bounds.height);

            if offset < content_bounds.height - bounds.height {
                offset -= offset % y_step;
            }

            self.offset_y = Offset::Absolute(
                offset.min((content_bounds.height - bounds.height).max(0.0))
            );
        }
    }

    /// Returns the scrolling translation of the [`State`], given a [`Direction`],
    /// the bounds of the [`CustomScrollable`] and its contents.
    fn translation(
        &self,
        direction: Direction,
        bounds: Rectangle,
        content_bounds: Rectangle,
        x_step_size: Option<f32>,
        y_step_size: Option<f32>
    ) -> Vector {
        Vector::new(
            if let Some(horizontal) = direction.horizontal() {
                let mut offset = self.offset_x
                    .translation(bounds.width, content_bounds.width, horizontal.alignment)
                    .round();

                if let Some(x_step) = x_step_size {
                    offset -= offset % x_step;
                }

                offset
            } else {
                0.0
            },
            if let Some(vertical) = direction.vertical() {
                let mut offset = self.offset_y
                    .translation(bounds.height, content_bounds.height, vertical.alignment)
                    .round();

                if let Some(y_step) = y_step_size {
                    offset -= offset % y_step;
                }

                offset
            } else {
                0.0
            }
        )
    }

    fn scrollers_grabbed(&self) -> bool {
        matches!(
            self.interaction,
            Interaction::YScrollerGrabbed(_) | Interaction::XScrollerGrabbed(_)
        )
    }

    pub fn y_scroller_grabbed_at(&self) -> Option<f32> {
        let Interaction::YScrollerGrabbed(at) = self.interaction else {
            return None;
        };

        Some(at)
    }

    pub fn x_scroller_grabbed_at(&self) -> Option<f32> {
        let Interaction::XScrollerGrabbed(at) = self.interaction else {
            return None;
        };

        Some(at)
    }
}

#[derive(Debug)]
/// State of both [`Scrollbar`]s.
struct Scrollbars {
    y: Option<internals::Scrollbar>,
    x: Option<internals::Scrollbar>,
}

impl Scrollbars {
    /// Create y and/or x scrollbar(s) if content is overflowing the [`CustomScrollable`] bounds.
    fn new(
        state: &State,
        direction: Direction,
        bounds: Rectangle,
        content_bounds: Rectangle,
        scroll_buttons_size: Option<f32>
    ) -> Self {
        let translation = state.translation(direction, bounds, content_bounds, None, None);

        let show_scrollbar_x = direction
            .horizontal()
            .filter(|_scrollbar| content_bounds.width > bounds.width);

        let show_scrollbar_y = direction
            .vertical()
            .filter(|_scrollbar| content_bounds.height > bounds.height);

        let buttons_size = scroll_buttons_size.unwrap_or_default();

        let y_scrollbar = if let Some(vertical) = show_scrollbar_y {
            let Scrollbar { width, margin, scroller_width, .. } = *vertical;

            // Adjust the height of the vertical scrollbar if the horizontal scrollbar
            // is present
            let x_scrollbar_height = show_scrollbar_x.map_or(
                0.0,
                |h| h.width.max(h.scroller_width) + h.margin
            );

            let total_scrollbar_width = width.max(scroller_width) + 2.0 * margin;

            // Total bounds of the scrollbar + margin + scroller width
            let total_scrollbar_bounds = Rectangle {
                x: bounds.x + bounds.width - total_scrollbar_width,
                y: bounds.y + buttons_size,
                width: total_scrollbar_width,
                height: (bounds.height - x_scrollbar_height - buttons_size * 2.0).max(0.0),
            };

            // Bounds of just the scrollbar
            let scrollbar_bounds = Rectangle {
                x: bounds.x + bounds.width - total_scrollbar_width / 2.0 - width / 2.0,
                y: bounds.y + buttons_size,
                width,
                height: (bounds.height - x_scrollbar_height - buttons_size * 2.0).max(0.0),
            };

            let ratio = bounds.height / content_bounds.height;

            let scroller = if ratio >= 1.0 {
                None
            } else {
                // min height for easier grabbing with super tall content
                let scroller_height = (scrollbar_bounds.height * ratio).max(2.0);
                let scroller_offset =
                    (translation.y * ratio * scrollbar_bounds.height) / bounds.height;

                let scroller_bounds = Rectangle {
                    x: bounds.x + bounds.width - total_scrollbar_width / 2.0 - scroller_width / 2.0,
                    y: (scrollbar_bounds.y + scroller_offset).max(0.0),
                    width: scroller_width,
                    height: scroller_height,
                };

                Some(internals::Scroller {
                    bounds: scroller_bounds,
                })
            };

            Some(internals::Scrollbar {
                total_bounds: total_scrollbar_bounds,
                bounds: scrollbar_bounds,
                scroller,
                alignment: vertical.alignment,
                disabled: content_bounds.height <= bounds.height,
            })
        } else {
            None
        };

        let x_scrollbar = if let Some(horizontal) = show_scrollbar_x {
            let Scrollbar { width, margin, scroller_width, .. } = *horizontal;

            // Need to adjust the width of the horizontal scrollbar if the vertical scrollbar
            // is present
            let scrollbar_y_width = y_scrollbar.map_or(
                0.0,
                |scrollbar| scrollbar.total_bounds.width
            );

            let total_scrollbar_height = width.max(scroller_width) + 2.0 * margin;

            // Total bounds of the scrollbar + margin + scroller width - scroll buttons
            let total_scrollbar_bounds = Rectangle {
                x: bounds.x + buttons_size,
                y: bounds.y + bounds.height - total_scrollbar_height,
                width: (bounds.width - scrollbar_y_width - buttons_size * 2.0).max(0.0),
                height: total_scrollbar_height,
            };

            // Bounds of just the scrollbar
            let scrollbar_bounds = Rectangle {
                x: bounds.x + buttons_size,
                y: bounds.y + bounds.height - total_scrollbar_height / 2.0 - width / 2.0,
                width: (bounds.width - scrollbar_y_width - buttons_size * 2.0).max(0.0),
                height: width,
            };

            let ratio = bounds.width / content_bounds.width;

            let scroller = if ratio >= 1.0 {
                None
            } else {
                // min width for easier grabbing with extra wide content
                let scroller_length = (scrollbar_bounds.width * ratio).max(2.0);
                let scroller_offset =
                    (translation.x * ratio * scrollbar_bounds.width) / bounds.width;

                let scroller_bounds = Rectangle {
                    x: (scrollbar_bounds.x + scroller_offset).max(0.0),
                    y: bounds.y +
                    bounds.height -
                    total_scrollbar_height / 2.0 -
                    scroller_width / 2.0,
                    width: scroller_length,
                    height: scroller_width,
                };

                Some(internals::Scroller {
                    bounds: scroller_bounds,
                })
            };

            Some(internals::Scrollbar {
                total_bounds: total_scrollbar_bounds,
                bounds: scrollbar_bounds,
                scroller,
                alignment: horizontal.alignment,
                disabled: content_bounds.width <= bounds.width,
            })
        } else {
            None
        };

        Self {
            y: y_scrollbar,
            x: x_scrollbar,
        }
    }

    fn is_mouse_over(&self, cursor: mouse::Cursor) -> (bool, bool) {
        if let Some(cursor_position) = cursor.position() {
            (
                self.y
                    .as_ref()
                    .map(|scrollbar| scrollbar.is_mouse_over(cursor_position))
                    .unwrap_or(false),
                self.x
                    .as_ref()
                    .map(|scrollbar| scrollbar.is_mouse_over(cursor_position))
                    .unwrap_or(false),
            )
        } else {
            (false, false)
        }
    }

    fn is_y_disabled(&self) -> bool {
        self.y.map(|y| y.disabled).unwrap_or(false)
    }

    fn is_x_disabled(&self) -> bool {
        self.x.map(|x| x.disabled).unwrap_or(false)
    }

    fn grab_y_scroller(&self, cursor_position: Point) -> Option<f32> {
        let scrollbar = self.y?;
        let scroller = scrollbar.scroller?;

        if scrollbar.total_bounds.contains(cursor_position) {
            Some(
                if scroller.bounds.contains(cursor_position) {
                    (cursor_position.y - scroller.bounds.y) / scroller.bounds.height
                } else {
                    0.5
                }
            )
        } else {
            None
        }
    }

    fn grab_x_scroller(&self, cursor_position: Point) -> Option<f32> {
        let scrollbar = self.x?;
        let scroller = scrollbar.scroller?;

        if scrollbar.total_bounds.contains(cursor_position) {
            Some(
                if scroller.bounds.contains(cursor_position) {
                    (cursor_position.x - scroller.bounds.x) / scroller.bounds.width
                } else {
                    0.5
                }
            )
        } else {
            None
        }
    }

    fn active(&self) -> bool {
        self.y.is_some() || self.x.is_some()
    }
}

pub(super) mod internals {
    use iced::{ Point, Rectangle };

    use super::Anchor;

    #[derive(Debug, Copy, Clone)]
    pub struct Scrollbar {
        pub total_bounds: Rectangle,
        pub bounds: Rectangle,
        pub scroller: Option<Scroller>,
        pub alignment: Anchor,
        pub disabled: bool,
    }

    impl Scrollbar {
        /// Returns whether the mouse is over the scrollbar or not.
        pub fn is_mouse_over(&self, cursor_position: Point) -> bool {
            self.total_bounds.contains(cursor_position)
        }

        /// Returns the y-axis scrolled percentage from the cursor position.
        pub fn scroll_percentage_y(&self, grabbed_at: f32, cursor_position: Point) -> f32 {
            if let Some(scroller) = self.scroller {
                let percentage =
                    (cursor_position.y - self.bounds.y - scroller.bounds.height * grabbed_at) /
                    (self.bounds.height - scroller.bounds.height);

                match self.alignment {
                    Anchor::Start => percentage,
                    Anchor::End => 1.0 - percentage,
                }
            } else {
                0.0
            }
        }

        /// Returns the x-axis scrolled percentage from the cursor position.
        pub fn scroll_percentage_x(&self, grabbed_at: f32, cursor_position: Point) -> f32 {
            if let Some(scroller) = self.scroller {
                let percentage =
                    (cursor_position.x - self.bounds.x - scroller.bounds.width * grabbed_at) /
                    (self.bounds.width - scroller.bounds.width);

                match self.alignment {
                    Anchor::Start => percentage,
                    Anchor::End => 1.0 - percentage,
                }
            } else {
                0.0
            }
        }
    }

    /// The handle of a [`Scrollbar`].
    #[derive(Debug, Clone, Copy)]
    pub struct Scroller {
        /// The bounds of the [`Scroller`].
        pub bounds: Rectangle,
    }
}

/// The appearance of a scrollable.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    /// The [`custom_container::Style`] of a scrollable.
    pub container: custom_container::Style,
    /// The vertical [`Rail`] appearance.
    pub vertical_rail: Rail,
    /// The horizontal [`Rail`] appearance.
    pub horizontal_rail: Rail,
    /// The [`Background`] of the gap between a horizontal and vertical scrollbar.
    pub gap: Option<DynamicBackground>,
    /// The appearance of the [`AutoScroll`] overlay.
    pub auto_scroll: AutoScroll,
}

/// The appearance of the scrollbar of a scrollable.
#[derive(Debug, Clone, PartialEq)]
pub struct Rail {
    /// The [`Background`] of a scrollbar.
    pub background: Option<DynamicBackground>,
    /// The [`DynamicBorder`] of a scrollbar.
    pub border: DynamicBorder,
    /// The appearance of the [`Scroller`] of a scrollbar.
    pub scroller: Scroller,
    /// The optional [`ScrollButtons`] of the [`Rail`]
    pub scroll_buttons: Option<ScrollButtons>,
    /// The [`Shadow`] of the [`Rail`]
    pub shadow: Shadow,
    /// Whether or not the [`Rail`] snaps to the pixel grid
    pub snap: bool,
}

/// The appearance of the scroller of a scrollable.
#[derive(Debug, Clone, PartialEq)]
pub struct Scroller {
    /// The [`Background`] of the scroller.
    pub background: DynamicBackground,
    /// The [`DynamicBorder`] of the scroller.
    pub border: DynamicBorder,
    /// The [`Shadow`] of the scroller
    pub shadow: Shadow,
    /// Whether or not the [`Scroller`] snaps to the pixel grid
    pub snap: bool,
}

/// The appearance of the autoscroll overlay of a scrollable.
#[derive(Debug, Clone, PartialEq)]
pub struct AutoScroll {
    /// The [`Background`] of the [`AutoScroll`] overlay.
    pub background: DynamicBackground,
    /// The [`DynamicBorder`] of the [`AutoScroll`] overlay.
    pub border: DynamicBorder,
    /// The [`Shadow`] of the [`AutoScroll`] overlay.
    pub shadow: Shadow,
    /// Whether or not the [`AutoScroll`] snaps to the pixel grid
    pub snap: bool,
    /// The [`Color`] for the arrow icons of the [`AutoScroll`] overlay.
    pub icon: Color,
}

/// The appearance of the scroll buttons of a scrollable.
#[derive(Debug, Clone, PartialEq)]
pub struct ScrollButtons {
    /// The [`Background`] of the [`ScrollButtons`].
    pub background: DynamicBackground,
    /// The [`DynamicBorder`] of the [`ScrollButtons`].
    pub border: DynamicBorder,
    /// The [`Shadow`] of the [`ScrollButtons`].
    pub shadow: Shadow,
    /// The [`Color`] for the arrow icons of the [`ScrollButtons`].
    pub icon: Color,
    /// The icon for the [`ScrollButtons`] (should be oriented up by default)
    pub scroll_image: DynamicIcon,
    /// The icon for the bottom/left button (should be oriented down by default)
    ///
    /// defaults to the original scroll_image rotated
    pub bottom_image: Option<DynamicIcon>,
}

/// The size of a [`CustomScrollable`]
pub struct ScrollbarSize {
    pub scrollbar_size: f32,
    pub scroller_size: f32,
    pub button_size: Option<f32>,
}

/// The theme catalog of a [`CustomScrollable`].
pub trait Catalog: default_button::Catalog {
    /// The item class of the [`Catalog`].
    type Class<'a>;

    /// The default class produced by the [`Catalog`].
    fn default<'a>() -> <Self as Catalog>::Class<'a>;

    /// The [`Style`] of a class with the given status.
    fn style(&self, class: &<Self as Catalog>::Class<'_>, status: scrollable::Status) -> Style;

    fn get_scrollbar_size(&self) -> ScrollbarSize;
}

/// A styling function for a [`CustomScrollable`].
pub type StyleFn<'a, Theme> = Box<dyn (Fn(&Theme, scrollable::Status) -> Style) + 'a>;

impl Catalog for Theme {
    type Class<'a> = StyleFn<'a, Self>;

    fn default<'a>() -> <Self as Catalog>::Class<'a> {
        Box::new(default)
    }

    fn style(&self, class: &<Self as Catalog>::Class<'_>, status: scrollable::Status) -> Style {
        class(self, status)
    }

    fn get_scrollbar_size(&self) -> ScrollbarSize {
        ScrollbarSize {
            scrollbar_size: self.scrollbar_width,
            scroller_size: self.scroller_width.unwrap_or(self.scrollbar_width),
            button_size: self.scroll_buttons_size,
        }
    }
}

/// The default style of a [`CustomScrollable`].
pub fn default(theme: &Theme, status: scrollable::Status) -> Style {
    let scrollbar = Rail {
        background: theme.scrollbar_background.clone(),
        border: theme.scroll_area_border.clone().unwrap_or_else(|| theme.default_border.clone()),
        scroller: Scroller {
            background: theme.background.into(),
            border: theme.extruded_border2.clone().unwrap_or_else(|| theme.default_border.clone()),
            shadow: Shadow::default(),
            snap: theme.snap,
        },
        scroll_buttons: theme.scroll_buttons.clone(),
        shadow: theme.container_shadow,
        snap: theme.snap,
    };

    let auto_scroll = AutoScroll {
        background: theme.background.scale_alpha(0.9).into(),
        border: theme.autoscroll_border.clone().unwrap_or_else(|| theme.default_border.clone()),
        shadow: Shadow {
            color: Color::BLACK.scale_alpha(0.7),
            offset: Vector::ZERO,
            blur_radius: 2.0,
        },
        icon: theme.text_color.scale_alpha(0.8),
        snap: theme.snap,
    };

    match status {
        scrollable::Status::Active { .. } =>
            Style {
                container: custom_container::inset_content_container(theme),
                vertical_rail: scrollbar.clone(),
                horizontal_rail: scrollbar.clone(),
                gap: None,
                auto_scroll,
            },
        scrollable::Status::Hovered {
            is_horizontal_scrollbar_hovered,
            is_vertical_scrollbar_hovered,
            ..
        } => {
            let hovered_scrollbar = Rail {
                scroller: Scroller {
                    background: theme.background.into(),
                    ..scrollbar.scroller.clone()
                },
                ..scrollbar.clone()
            };

            Style {
                container: custom_container::inset_content_container(theme),
                vertical_rail: if is_vertical_scrollbar_hovered {
                    hovered_scrollbar.clone()
                } else {
                    scrollbar.clone()
                },
                horizontal_rail: if is_horizontal_scrollbar_hovered {
                    hovered_scrollbar.clone()
                } else {
                    scrollbar.clone()
                },
                gap: None,
                auto_scroll,
            }
        }
        scrollable::Status::Dragged {
            is_horizontal_scrollbar_dragged,
            is_vertical_scrollbar_dragged,
            ..
        } => {
            let dragged_scrollbar = Rail {
                scroller: Scroller {
                    background: theme.background.into(),
                    ..scrollbar.scroller.clone()
                },
                ..scrollbar.clone()
            };

            Style {
                container: custom_container::inset_content_container(theme),
                vertical_rail: if is_vertical_scrollbar_dragged {
                    dragged_scrollbar.clone()
                } else {
                    scrollbar.clone()
                },
                horizontal_rail: if is_horizontal_scrollbar_dragged {
                    dragged_scrollbar.clone()
                } else {
                    scrollbar.clone()
                },
                gap: None,
                auto_scroll,
            }
        }
    }
}
