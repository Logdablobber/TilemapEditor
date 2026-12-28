use std::borrow::Borrow;

use iced::{
    Color,
    Element,
    Event,
    Length,
    Padding,
    Pixels,
    Point,
    Rectangle,
    Shadow,
    Size,
    Vector,
    advanced::{
        Clipboard,
        Layout,
        Shell,
        Text,
        Widget,
        graphics::geometry::{ self, frame::Backend as _ },
        layout,
        renderer,
        text::{ self, paragraph },
        widget::{ Tree, tree },
    },
    alignment,
    keyboard,
    mouse,
    overlay,
    touch,
    widget::{ button, canvas, svg },
    window,
};

use crate::{
    ASSETS,
    brush::tile_brush::DynamicIcon,
    log,
    theme::Theme,
    utils::globals,
    widgets::primitives::{
        custom_container::{ self, DynamicBackground, DynamicBorder },
        custom_menu::{ self, CustomMenu },
        default_button,
    },
};

pub fn custom_pick_list<'a, T, L, V, Message, Theme, Renderer>(
    options: L,
    selected: Option<V>,
    on_select: impl (Fn(T) -> Message) + 'a
)
    -> CustomPickList<'a, T, L, V, Message, Theme, Renderer>
    where
        T: ToString + PartialEq + Clone,
        L: Borrow<[T]> + 'a,
        V: Borrow<T> + 'a,
        Message: Clone,
        Theme: Catalog,
        Renderer: text::Renderer + geometry::Renderer
{
    CustomPickList::new(options, selected, on_select)
        .padding(
            Padding::default()
                .horizontal(globals::PIXEL_SIZE * 5.0)
                .vertical(globals::PIXEL_SIZE * 2.0)
        )
        .button_icon(DynamicIcon::Svg(ASSETS.svgs["win95-scroll-down"].clone())) // TODO: Make this by theme
        .button_width(Some(globals::PIXEL_SIZE * 16.0))
}

pub struct CustomPickList<'a, T, L, V, Message, Theme, Renderer = iced::Renderer>
    where
        T: ToString + PartialEq + Clone,
        L: Borrow<[T]> + 'a,
        V: Borrow<T> + 'a,
        Theme: Catalog,
        Renderer: text::Renderer + geometry::Renderer {
    on_select: Box<dyn (Fn(T) -> Message) + 'a>,
    on_open: Option<Message>,
    on_close: Option<Message>,
    options: L,
    placeholder: Option<String>,
    selected: Option<V>,
    width: Length,
    padding: Padding,
    text_size: Option<Pixels>,
    text_line_height: text::LineHeight,
    text_shaping: text::Shaping,
    font: Option<Renderer::Font>,
    class: <Theme as Catalog>::Class<'a>,
    menu_class: <Theme as custom_menu::Catalog>::Class<'a>,
    button_class: <Theme as default_button::Catalog>::Class<'a>,
    last_status: Option<Status>,
    menu_height: Length,
    button_icon: Option<DynamicIcon>,
    button_status: button::Status,
    button_width: Option<f32>,
}

impl<'a, T, L, V, Message, Theme, Renderer> CustomPickList<'a, T, L, V, Message, Theme, Renderer>
    where
        T: ToString + PartialEq + Clone,
        L: Borrow<[T]> + 'a,
        V: Borrow<T> + 'a,
        Message: Clone,
        Theme: Catalog,
        Renderer: text::Renderer + geometry::Renderer
{
    /// Creates a new [`CustomPickList`] with the given list of options, the current
    /// selected value, and the message to produce when an option is selected.
    pub fn new(options: L, selected: Option<V>, on_select: impl (Fn(T) -> Message) + 'a) -> Self {
        Self {
            on_select: Box::new(on_select),
            on_open: None,
            on_close: None,
            options,
            placeholder: None,
            selected,
            width: Length::Shrink,
            padding: globals::PIXEL_SIZE.into(),
            text_size: None,
            text_line_height: text::LineHeight::default(),
            text_shaping: text::Shaping::default(),
            font: None,
            class: <Theme as Catalog>::default(),
            menu_class: <Theme as Catalog>::default_menu(),
            button_class: <Theme as Catalog>::default_button(),
            last_status: None,
            menu_height: Length::Shrink,
            button_status: button::Status::Active,
            button_width: None,
            button_icon: None,
        }
    }

    /// Sets the placeholder of the [`CustomPickList`].
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets the width of the [`CustomPickList`].
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height of the [`CustomMenu`].
    pub fn menu_height(mut self, menu_height: impl Into<Length>) -> Self {
        self.menu_height = menu_height.into();
        self
    }

    /// Sets the [`Padding`] of the [`CustomPickList`].
    pub fn padding<P: Into<Padding>>(mut self, padding: P) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the text size of the [`CustomPickList`].
    pub fn text_size(mut self, size: impl Into<Pixels>) -> Self {
        self.text_size = Some(size.into());
        self
    }

    /// Sets the text [`text::LineHeight`] of the [`CustomPickList`].
    pub fn text_line_height(mut self, line_height: impl Into<text::LineHeight>) -> Self {
        self.text_line_height = line_height.into();
        self
    }

    /// Sets the [`text::Shaping`] strategy of the [`CustomPickList`].
    pub fn text_shaping(mut self, shaping: text::Shaping) -> Self {
        self.text_shaping = shaping;
        self
    }

    /// Sets the font of the [`CustomPickList`].
    pub fn font(mut self, font: impl Into<Renderer::Font>) -> Self {
        self.font = Some(font.into());
        self
    }

    /// Sets the [`DynamicIcon`] of the [`CustomPickList`]'s button.
    pub fn button_icon(mut self, icon: DynamicIcon) -> Self {
        self.button_icon = Some(icon);
        self
    }

    /// Sets the message that will be produced when the [`CustomPickList`] is opened.
    pub fn on_open(mut self, on_open: Message) -> Self {
        self.on_open = Some(on_open);
        self
    }

    /// Sets the message that will be produced when the [`CustomPickList`] is closed.
    pub fn on_close(mut self, on_close: Message) -> Self {
        self.on_close = Some(on_close);
        self
    }

    /// Sets the width of the button for the [`CustomPickList`].
    /// if this is [`None`], there will not be a button
    pub fn button_width(mut self, width: Option<f32>) -> Self {
        self.button_width = width;
        self
    }

    /// Sets the style of the [`CustomPickList`].
    #[must_use]
    pub fn style(mut self, style: impl (Fn(&Theme, Status) -> Style) + 'a) -> Self
        where <Theme as Catalog>::Class<'a>: From<StyleFn<'a, Theme>>
    {
        self.class = (Box::new(style) as StyleFn<'a, Theme>).into();
        self
    }

    /// Sets the style of the [`CustomMenu`].
    #[must_use]
    pub fn menu_style(mut self, style: impl (Fn(&Theme) -> custom_menu::Style) + 'a) -> Self
        where <Theme as custom_menu::Catalog>::Class<'a>: From<custom_menu::StyleFn<'a, Theme>>
    {
        self.menu_class = (Box::new(style) as custom_menu::StyleFn<'a, Theme>).into();
        self
    }

    /// Sets the style of the [`DefaultButton`].
    #[must_use]
    pub fn button_style(
        mut self,
        style: impl (Fn(&Theme, button::Status) -> default_button::Style) + 'a
    ) -> Self
        where
            <Theme as default_button::Catalog>::Class<'a>: From<default_button::StyleFn<'a, Theme>>
    {
        self.button_class = (Box::new(style) as default_button::StyleFn<'a, Theme>).into();
        self
    }

    /// Sets the style class of the [`CustomPickList`].
    #[must_use]
    pub fn class(mut self, class: impl Into<<Theme as Catalog>::Class<'a>>) -> Self {
        self.class = class.into();
        self
    }

    /// Sets the style class of the [`CustomMenu`].
    #[must_use]
    pub fn menu_class(
        mut self,
        class: impl Into<<Theme as custom_menu::Catalog>::Class<'a>>
    ) -> Self {
        self.menu_class = class.into();
        self
    }

    fn get_button_rect<'b>(&self, bounds: &Rectangle, theme: &Theme) -> Option<Rectangle> {
        if let Some(width) = self.button_width {
            let style = Catalog::style(
                theme,
                &self.class,
                self.last_status.unwrap_or(Status::Active)
            );

            let border_padding = style.border.get_size();

            let size = Size::new(width, bounds.height - border_padding.top - border_padding.bottom);

            return Some(
                Rectangle::new(
                    Point::new(
                        bounds.x + bounds.width - border_padding.right - size.width,
                        bounds.y + border_padding.top
                    ),
                    size
                )
            );
        }

        None
    }
}

impl<'a, T, L, V, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for CustomPickList<'a, T, L, V, Message, Theme, Renderer>
    where
        T: Clone + ToString + PartialEq + 'a,
        L: Borrow<[T]>,
        V: Borrow<T>,
        Message: Clone + 'a,
        Theme: Catalog + 'a,
        Renderer: text::Renderer + geometry::Renderer + iced::advanced::svg::Renderer + 'a
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Renderer::Paragraph>::new())
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: self.width,
            height: Length::Shrink,
        }
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits
    ) -> layout::Node {
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();

        let font = self.font.unwrap_or_else(|| renderer.default_font());
        let text_size = self.text_size.unwrap_or_else(|| renderer.default_size());
        let options = self.options.borrow();

        state.options.resize_with(options.len(), Default::default);

        let option_text = Text {
            content: "",
            bounds: Size::new(f32::INFINITY, self.text_line_height.to_absolute(text_size).into()),
            size: text_size,
            line_height: self.text_line_height,
            font,
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Center,
            shaping: self.text_shaping,
            wrapping: text::Wrapping::default(),
        };

        for (option, paragraph) in options.iter().zip(state.options.iter_mut()) {
            let label = option.to_string();

            let _ = paragraph.update(Text {
                content: &label,
                ..option_text
            });
        }

        if let Some(placeholder) = &self.placeholder {
            let _ = state.placeholder.update(Text {
                content: placeholder,
                ..option_text
            });
        }

        let max_width = match self.width {
            Length::Shrink => {
                let labels_width = state.options
                    .iter()
                    .fold(0.0, |width, paragraph| { f32::max(width, paragraph.min_width()) });

                labels_width.max(
                    self.placeholder
                        .as_ref()
                        .map(|_| state.placeholder.min_width())
                        .unwrap_or(0.0)
                )
            }
            _ => 0.0,
        };

        let size = {
            let intrinsic = Size::new(
                max_width + text_size.0 + self.padding.left,
                f32::from(self.text_line_height.to_absolute(text_size))
            );

            limits
                .width(self.width)
                .shrink(self.padding)
                .resolve(self.width, Length::Shrink, intrinsic)
                .expand(self.padding)
        };

        layout::Node::new(size)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle
    ) {
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();

        match event {
            | Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if cursor.is_over(layout.bounds()) {
                    self.button_status = button::Status::Pressed;
                    shell.request_redraw();
                    shell.capture_event();
                }
            }
            | Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                if self.button_status == button::Status::Pressed {
                    if cursor.is_over(layout.bounds()) {
                        self.button_status = button::Status::Hovered;
                    } else {
                        self.button_status = button::Status::Active;
                    }
                }

                if state.is_open {
                    // Event wasn't processed by overlay, so cursor was clicked either outside its
                    // bounds or on the drop-down, either way we close the overlay.
                    state.is_open = false;

                    if let Some(on_close) = &self.on_close {
                        shell.publish(on_close.clone());
                    }

                    shell.capture_event();
                } else if cursor.is_over(layout.bounds()) {
                    let selected = self.selected.as_ref().map(Borrow::borrow);

                    state.is_open = true;
                    state.hovered_option = self.options
                        .borrow()
                        .iter()
                        .position(|option| Some(option) == selected);

                    if let Some(on_open) = &self.on_open {
                        shell.publish(on_open.clone());
                    }

                    shell.capture_event();
                }
            }
            | Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. }) => {
                if cursor.is_over(layout.bounds()) {
                    if self.button_status == button::Status::Active {
                        self.button_status = button::Status::Hovered;
                    }
                } else if self.button_status == button::Status::Hovered {
                    self.button_status = button::Status::Active;
                }
            }
            Event::Mouse(
                mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Lines { y, .. } },
            ) => {
                if
                    state.keyboard_modifiers.command() &&
                    cursor.is_over(layout.bounds()) &&
                    !state.is_open
                {
                    fn find_next<'a, T: PartialEq>(
                        selected: &'a T,
                        mut options: impl Iterator<Item = &'a T>
                    ) -> Option<&'a T> {
                        let _ = options.find(|&option| option == selected);

                        options.next()
                    }

                    let options = self.options.borrow();
                    let selected = self.selected.as_ref().map(Borrow::borrow);

                    let next_option = if *y < 0.0 {
                        if let Some(selected) = selected {
                            find_next(selected, options.iter())
                        } else {
                            options.first()
                        }
                    } else if *y > 0.0 {
                        if let Some(selected) = selected {
                            find_next(selected, options.iter().rev())
                        } else {
                            options.last()
                        }
                    } else {
                        None
                    };

                    if let Some(next_option) = next_option {
                        shell.publish((self.on_select)(next_option.clone()));
                    }

                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.keyboard_modifiers = *modifiers;
            }
            _ => {}
        }

        let status = {
            let is_hovered = cursor.is_over(layout.bounds());

            if state.is_open {
                Status::Opened { is_hovered }
            } else if is_hovered {
                Status::Hovered
            } else {
                Status::Active
            }
        };

        if let Event::Window(window::Event::RedrawRequested(_now)) = event {
            self.last_status = Some(status);
        } else if self.last_status.is_some_and(|last_status| last_status != status) {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let is_mouse_over = cursor.is_over(bounds);

        if is_mouse_over {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle
    ) {
        let font = self.font.unwrap_or_else(|| renderer.default_font());
        let selected = self.selected.as_ref().map(Borrow::borrow);

        let bounds = layout.bounds();

        let style = Catalog::style(theme, &self.class, self.last_status.unwrap_or(Status::Active));

        custom_container::draw_borders(
            renderer,
            viewport,
            &bounds,
            &(custom_container::Style {
                text_color: Some(style.text_color),
                background: Some(style.background.clone()),
                border: style.border.clone(),
                shadow: style.shadow,
                snap: style.snap,
            })
        );

        if
            let Some(icon) = &self.button_icon &&
            let Some(button_bounds) = self.get_button_rect(&bounds, theme)
        {
            let button_style = default_button::Catalog::style(
                theme,
                &self.button_class,
                self.button_status
            );

            let clipped_bounds = custom_container::draw_borders(
                renderer,
                viewport,
                &button_bounds,
                &(custom_container::Style {
                    text_color: Some(button_style.text_color),
                    background: Some(button_style.background.clone()),
                    border: button_style.border.clone(),
                    shadow: button_style.shadow,
                    snap: button_style.snap,
                })
            );

            renderer.with_layer(clipped_bounds, |renderer| {
                let mut frame = canvas::Frame::with_bounds(renderer, clipped_bounds);

                match icon {
                    DynamicIcon::Image(image) => {
                        let x_offset = (button_bounds.width - (image.width as f32)) * 0.5;
                        let y_offset = (button_bounds.height - (image.height as f32)) * 0.5;

                        frame.draw_image(
                            Rectangle {
                                x: button_bounds.x + x_offset,
                                y: button_bounds.y + y_offset,
                                ..button_bounds
                            },
                            &image.handle
                        );
                    }
                    DynamicIcon::Svg(handle) => {
                        let svg_size = renderer.measure_svg(handle);

                        let x_offset = (button_bounds.width - (svg_size.width as f32)) * 0.5;
                        let y_offset = (button_bounds.height - (svg_size.height as f32)) * 0.5;

                        frame.draw_svg(
                            Rectangle {
                                x: button_bounds.x + x_offset,
                                y: button_bounds.y + y_offset,
                                width: svg_size.width as f32,
                                height: svg_size.height as f32,
                            },
                            handle
                        );
                    }
                }

                renderer.draw_geometry(frame.into_geometry());
            });
        }

        renderer.with_layer(*viewport, |renderer| {
            let label = selected.map(ToString::to_string);

            if let Some(label) = label.or_else(|| self.placeholder.clone()) {
                let text_size = self.text_size.unwrap_or_else(|| renderer.default_size());

                renderer.fill_text(
                    Text {
                        content: label,
                        size: text_size,
                        line_height: self.text_line_height,
                        font,
                        bounds: Size::new(
                            bounds.width - self.padding.x(),
                            f32::from(self.text_line_height.to_absolute(text_size))
                        ),
                        align_x: text::Alignment::Default,
                        align_y: alignment::Vertical::Center,
                        shaping: self.text_shaping,
                        wrapping: text::Wrapping::default(),
                    },
                    Point::new(bounds.x + self.padding.left, bounds.center_y()),
                    if selected.is_some() {
                        style.text_color
                    } else {
                        style.placeholder_color
                    },
                    *viewport
                );
            }
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();
        let font = self.font.unwrap_or_else(|| renderer.default_font());

        if state.is_open {
            let bounds = layout.bounds();

            let on_select = &self.on_select;

            let mut menu = CustomMenu::new(
                &mut state.menu,
                self.options.borrow(),
                &mut state.hovered_option,
                |option| {
                    state.is_open = false;

                    on_select(option)
                },
                None,
                &self.menu_class
            )
                .width(bounds.width)
                .padding(self.padding)
                .font(font)
                .text_shaping(self.text_shaping)
                .text_line_height(self.text_line_height);

            if let Some(text_size) = self.text_size {
                menu = menu.text_size(text_size);
            }

            Some(
                menu.overlay(
                    layout.position() + translation,
                    Rectangle::INFINITE,
                    bounds.height,
                    self.menu_height
                )
            )
        } else {
            None
        }
    }
}

impl<'a, T, L, V, Message, Theme, Renderer> From<
    CustomPickList<'a, T, L, V, Message, Theme, Renderer>
>
    for Element<'a, Message, Theme, Renderer>
    where
        T: Clone + ToString + PartialEq + 'a,
        L: Borrow<[T]> + 'a,
        V: Borrow<T> + 'a,
        Message: Clone + 'a,
        Theme: Catalog + 'a,
        Renderer: text::Renderer + geometry::Renderer + iced::advanced::svg::Renderer + 'a
{
    fn from(pick_list: CustomPickList<'a, T, L, V, Message, Theme, Renderer>) -> Self {
        Self::new(pick_list)
    }
}

#[derive(Debug)]
struct State<P: text::Paragraph> {
    menu: custom_menu::State,
    keyboard_modifiers: keyboard::Modifiers,
    is_open: bool,
    hovered_option: Option<usize>,
    options: Vec<paragraph::Plain<P>>,
    placeholder: paragraph::Plain<P>,
}

impl<P: text::Paragraph> State<P> {
    /// Creates a new [`State`] for a [`CustomPickList`].
    fn new() -> Self {
        Self {
            menu: custom_menu::State::default(),
            keyboard_modifiers: keyboard::Modifiers::default(),
            is_open: bool::default(),
            hovered_option: Option::default(),
            options: Vec::new(),
            placeholder: paragraph::Plain::default(),
        }
    }
}

impl<P: text::Paragraph> Default for State<P> {
    fn default() -> Self {
        Self::new()
    }
}

/// The possible status of a [`CustomPickList`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// The [`CustomPickList`] can be interacted with.
    Active,
    /// The [`CustomPickList`] can be interacted with.
    Disabled,
    /// The [`CustomPickList`] is being hovered.
    Hovered,
    /// The [`CustomPickList`] is open.
    Opened {
        /// Whether the [`CustomPickList`] is hovered, while open.
        is_hovered: bool,
    },
}

/// The appearance of a pick list.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    /// The text [`Color`] of the pick list.
    pub text_color: Color,
    /// The placeholder [`Color`] of the pick list.
    pub placeholder_color: Color,
    /// The handle [`Color`] of the pick list.
    pub handle_color: Color,
    /// The [`DynamicBackground`] of the pick list.
    pub background: DynamicBackground,
    /// The [`DynamicBorder`] of the pick list.
    pub border: DynamicBorder,
    /// The [`Shadow`] of the pick list.
    pub shadow: Shadow,
    /// Whether or not the pick list should snap to the pixel grid
    pub snap: bool,
}

/// The theme catalog of a [`CustomPickList`].
pub trait Catalog: custom_menu::Catalog + default_button::Catalog {
    /// The item class of the [`Catalog`].
    type Class<'a>;

    /// The default class produced by the [`Catalog`].
    fn default<'a>() -> <Self as Catalog>::Class<'a>;

    /// The default class for the menu of the [`CustomPickList`].
    fn default_menu<'a>() -> <Self as custom_menu::Catalog>::Class<'a> {
        <Self as custom_menu::Catalog>::default()
    }

    /// The default class for the button of the [`CustomPickList`]
    fn default_button<'a>() -> <Self as default_button::Catalog>::Class<'a> {
        <Self as default_button::Catalog>::default()
    }

    /// The [`Style`] of a class with the given status.
    fn style(&self, class: &<Self as Catalog>::Class<'_>, status: Status) -> Style;
}

/// A styling function for a [`CustomPickList`].
///
/// This is just a boxed closure: `Fn(&Theme, Status) -> Style`.
pub type StyleFn<'a, Theme> = Box<dyn (Fn(&Theme, Status) -> Style) + 'a>;

impl Catalog for Theme {
    type Class<'a> = StyleFn<'a, Self>;

    fn default<'a>() -> StyleFn<'a, Self> {
        Box::new(default)
    }

    fn style(&self, class: &StyleFn<'_, Self>, status: Status) -> Style {
        class(self, status)
    }
}

/// The default style of the field of a [`CustomPickList`].
pub fn default(theme: &Theme, status: Status) -> Style {
    let active = Style {
        text_color: theme.text_color,
        background: theme.content_background.into(),
        placeholder_color: theme.secondary_text_color,
        handle_color: theme.text_color,
        border: theme.inset_content_border
            .clone()
            .unwrap_or_else(|| {
                theme.inset_border.clone().unwrap_or_else(|| theme.default_border.clone())
            }),
        shadow: theme.container_shadow,
        snap: theme.snap,
    };

    match status {
        Status::Active | Status::Hovered | Status::Opened { .. } => active,
        Status::Disabled =>
            Style {
                background: theme.background.into(),
                text_color: theme.secondary_text_color,
                ..active
            },
    }
}
