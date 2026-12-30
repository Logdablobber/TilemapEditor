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
        graphics::geometry,
        layout,
        overlay,
        renderer::{ self },
        text,
        widget::{ Tree, tree },
    },
    alignment,
    mouse,
    touch,
    window,
};

use crate::{
    theme::Theme,
    widgets::primitives::{
        custom_container::{ self, DynamicBackground, DynamicBorder },
        custom_scrollable::{ self, CustomScrollable },
    },
};

/// A list of selectable options.
pub struct CustomMenu<'a, 'b, T, Message, Theme = crate::Theme, Renderer = crate::Renderer>
    where Theme: Catalog, Renderer: text::Renderer + geometry::Renderer, 'b: 'a {
    state: &'a mut State,
    options: &'a [T],
    hovered_option: &'a mut Option<usize>,
    on_selected: Box<dyn (FnMut(T) -> Message) + 'a>,
    on_option_hovered: Option<&'a dyn Fn(T) -> Message>,
    width: f32,
    padding: Padding,
    text_size: Option<Pixels>,
    text_line_height: text::LineHeight,
    text_shaping: text::Shaping,
    font: Option<Renderer::Font>,
    class: &'a <Theme as Catalog>::Class<'b>,
}

impl<'a, 'b, T, Message, Theme, Renderer> CustomMenu<'a, 'b, T, Message, Theme, Renderer>
    where
        T: ToString + Clone,
        Message: 'a,
        Theme: Catalog + 'a,
        Renderer: text::Renderer + geometry::Renderer + 'a,
        'b: 'a
{
    /// Creates a new [`CustomMenu`] with the given [`State`], a list of options,
    /// the message to produced when an option is selected, and its [`Style`].
    pub fn new(
        state: &'a mut State,
        options: &'a [T],
        hovered_option: &'a mut Option<usize>,
        on_selected: impl (FnMut(T) -> Message) + 'a,
        on_option_hovered: Option<&'a dyn Fn(T) -> Message>,
        class: &'a <Theme as Catalog>::Class<'b>
    ) -> Self {
        CustomMenu {
            state,
            options,
            hovered_option,
            on_selected: Box::new(on_selected),
            on_option_hovered,
            width: 0.0,
            padding: Padding::ZERO,
            text_size: None,
            text_line_height: text::LineHeight::default(),
            text_shaping: text::Shaping::default(),
            font: None,
            class,
        }
    }

    /// Sets the width of the [`CustomMenu`].
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets the [`Padding`] of the [`CustomMenu`].
    pub fn padding<P: Into<Padding>>(mut self, padding: P) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the text size of the [`CustomMenu`].
    pub fn text_size(mut self, text_size: impl Into<Pixels>) -> Self {
        self.text_size = Some(text_size.into());
        self
    }

    /// Sets the text [`text::LineHeight`] of the [`CustomMenu`].
    pub fn text_line_height(mut self, line_height: impl Into<text::LineHeight>) -> Self {
        self.text_line_height = line_height.into();
        self
    }

    /// Sets the [`text::Shaping`] strategy of the [`CustomMenu`].
    pub fn text_shaping(mut self, shaping: text::Shaping) -> Self {
        self.text_shaping = shaping;
        self
    }

    /// Sets the font of the [`CustomMenu`].
    pub fn font(mut self, font: impl Into<Renderer::Font>) -> Self {
        self.font = Some(font.into());
        self
    }

    /// Turns the [`CustomMenu`] into an overlay [`Element`] at the given target
    /// position.
    ///
    /// The `target_height` will be used to display the menu either on top
    /// of the target or under it, depending on the screen position and the
    /// dimensions of the [`CustomMenu`].
    pub fn overlay(
        self,
        position: Point,
        viewport: Rectangle,
        target_height: f32,
        menu_height: Length
    ) -> overlay::Element<'a, Message, Theme, Renderer> {
        overlay::Element::new(
            Box::new(Overlay::new(position, viewport, self, target_height, menu_height))
        )
    }
}

/// The local state of a [`CustomMenu`].
#[derive(Debug)]
pub struct State {
    tree: Tree,
}

impl State {
    /// Creates a new [`State`] for a [`CustomMenu`].
    pub fn new() -> Self {
        Self {
            tree: Tree::empty(),
        }
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

struct Overlay<'a, 'b, Message, Theme, Renderer>
    where Theme: Catalog, Renderer: text::Renderer + geometry::Renderer {
    position: Point,
    viewport: Rectangle,
    tree: &'a mut Tree,
    list: CustomScrollable<'a, Message, Theme, Renderer>,
    width: f32,
    target_height: f32,
    class: &'a <Theme as Catalog>::Class<'b>,
}

impl<'a, 'b, Message, Theme, Renderer> Overlay<'a, 'b, Message, Theme, Renderer>
    where
        Message: 'a,
        Theme: Catalog + custom_scrollable::Catalog + 'a,
        Renderer: text::Renderer + geometry::Renderer + 'a,
        'b: 'a
{
    pub fn new<T>(
        position: Point,
        viewport: Rectangle,
        menu: CustomMenu<'a, 'b, T, Message, Theme, Renderer>,
        target_height: f32,
        menu_height: Length
    ) -> Self
        where T: Clone + ToString
    {
        let CustomMenu {
            state,
            options,
            hovered_option,
            on_selected,
            on_option_hovered,
            width,
            padding,
            font,
            text_size,
            text_line_height,
            text_shaping,
            class,
        } = menu;

        let list = CustomScrollable::new(List {
            options,
            hovered_option,
            on_selected,
            on_option_hovered,
            font,
            text_size,
            text_line_height,
            text_shaping,
            padding,
            class,
        }).height(menu_height);

        state.tree.diff(&list as &dyn Widget<_, _, _>);

        Self {
            position,
            viewport,
            tree: &mut state.tree,
            list,
            width,
            target_height,
            class,
        }
    }
}

impl<Message, Theme, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for Overlay<'_, '_, Message, Theme, Renderer>
    where Theme: Catalog, Renderer: text::Renderer + geometry::Renderer
{
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let space_below = bounds.height - (self.position.y + self.target_height);
        // TODO: Potentially add back having the list above?

        let limits = layout::Limits
            ::new(Size::ZERO, Size::new(bounds.width - self.position.x, space_below))
            .width(self.width);

        let node = self.list.layout(self.tree, renderer, &limits);

        node.move_to(self.position + Vector::new(0.0, self.target_height))
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>
    ) {
        let bounds = layout.bounds();

        self.list.update(self.tree, event, layout, cursor, renderer, clipboard, shell, &bounds);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer
    ) -> mouse::Interaction {
        self.list.mouse_interaction(self.tree, layout, cursor, &self.viewport, renderer)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        defaults: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor
    ) {
        let bounds = layout.bounds();

        let style = Catalog::style(theme, self.class);

        let clipped_bounds = custom_container::draw_borders(
            renderer,
            &self.viewport,
            &bounds,
            &(custom_container::Style {
                text_color: Some(style.text_color),
                background: Some(style.background.clone()),
                border: style.border.clone(),
                shadow: style.shadow.clone(),
                snap: style.snap,
            })
        );

        renderer.with_layer(bounds, |renderer| {
            self.list.draw(self.tree, renderer, theme, defaults, layout, cursor, &clipped_bounds);
        });
    }
}

struct List<'a, 'b, T, Message, Theme, Renderer>
    where Theme: Catalog, Renderer: text::Renderer + geometry::Renderer {
    options: &'a [T],
    hovered_option: &'a mut Option<usize>,
    on_selected: Box<dyn (FnMut(T) -> Message) + 'a>,
    on_option_hovered: Option<&'a dyn Fn(T) -> Message>,
    padding: Padding,
    text_size: Option<Pixels>,
    text_line_height: text::LineHeight,
    text_shaping: text::Shaping,
    font: Option<Renderer::Font>,
    class: &'a <Theme as Catalog>::Class<'b>,
}

struct ListState {
    is_hovered: Option<bool>,
}

impl<T, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for List<'_, '_, T, Message, Theme, Renderer>
    where T: Clone + ToString, Theme: Catalog, Renderer: text::Renderer + geometry::Renderer
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Option<bool>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ListState { is_hovered: None })
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: Length::Fill,
            height: Length::Shrink,
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits
    ) -> layout::Node {
        use std::f32;

        let text_size = self.text_size.unwrap_or_else(|| renderer.default_size());

        let text_line_height = self.text_line_height.to_absolute(text_size);

        let size = {
            let intrinsic = Size::new(
                0.0,
                (f32::from(text_line_height) + self.padding.y()) * (self.options.len() as f32)
            );

            limits.resolve(Length::Fill, Length::Shrink, intrinsic)
        };

        layout::Node::new(size)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle
    ) {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if
                    cursor.is_over(layout.bounds()) &&
                    let Some(index) = *self.hovered_option &&
                    let Some(option) = self.options.get(index)
                {
                    shell.publish((self.on_selected)(option.clone()));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(cursor_position) = cursor.position_in(layout.bounds()) {
                    let text_size = self.text_size.unwrap_or_else(|| renderer.default_size());

                    let option_height =
                        f32::from(self.text_line_height.to_absolute(text_size)) + self.padding.y();

                    let new_hovered_option = (cursor_position.y / option_height) as usize;

                    if
                        *self.hovered_option != Some(new_hovered_option) &&
                        let Some(option) = self.options.get(new_hovered_option)
                    {
                        if let Some(on_option_hovered) = self.on_option_hovered {
                            shell.publish(on_option_hovered(option.clone()));
                        }

                        shell.request_redraw();
                    }

                    *self.hovered_option = Some(new_hovered_option);
                }
            }
            Event::Touch(touch::Event::FingerPressed { .. }) => {
                if let Some(cursor_position) = cursor.position_in(layout.bounds()) {
                    let text_size = self.text_size.unwrap_or_else(|| renderer.default_size());

                    let option_height =
                        f32::from(self.text_line_height.to_absolute(text_size)) + self.padding.y();

                    *self.hovered_option = Some((cursor_position.y / option_height) as usize);

                    if
                        let Some(index) = *self.hovered_option &&
                        let Some(option) = self.options.get(index)
                    {
                        shell.publish((self.on_selected)(option.clone()));
                        shell.capture_event();
                    }
                }
            }
            _ => {}
        }

        let state = tree.state.downcast_mut::<ListState>();

        if let Event::Window(window::Event::RedrawRequested(_now)) = event {
            state.is_hovered = Some(cursor.is_over(layout.bounds()));
        } else if
            state.is_hovered.is_some_and(|is_hovered| {
                is_hovered != cursor.is_over(layout.bounds())
            })
        {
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
        let is_mouse_over = cursor.is_over(layout.bounds());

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
        let style = Catalog::style(theme, self.class);
        let bounds = layout.bounds();

        let text_size = self.text_size.unwrap_or_else(|| renderer.default_size());
        let option_height =
            f32::from(self.text_line_height.to_absolute(text_size)) + self.padding.y();

        let offset = viewport.y - bounds.y;
        let start = (offset / option_height) as usize;
        let end = ((offset + viewport.height) / option_height).ceil() as usize;

        let visible_options = &self.options[start..end.min(self.options.len())];

        for (i, option) in visible_options.iter().enumerate() {
            let i = start + i;
            let is_selected = *self.hovered_option == Some(i);

            let bounds = Rectangle {
                x: bounds.x,
                y: bounds.y + option_height * (i as f32),
                width: bounds.width,
                height: option_height,
            };

            if is_selected {
                let border_size = style.border.get_size();

                custom_container::draw_background(
                    renderer,
                    &style.selected_background,
                    style.shadow,
                    style.snap,
                    &(Rectangle {
                        x: bounds.x + border_size.left,
                        width: bounds.width - border_size.left - border_size.right,
                        ..bounds
                    }),
                    viewport
                );
            }

            renderer.with_layer(bounds, |renderer| {
                renderer.fill_text(
                    Text {
                        content: option.to_string(),
                        bounds: Size::new(f32::INFINITY, bounds.height),
                        size: text_size,
                        line_height: self.text_line_height,
                        font: self.font.unwrap_or_else(|| renderer.default_font()),
                        align_x: text::Alignment::Default,
                        align_y: alignment::Vertical::Center,
                        shaping: self.text_shaping,
                        wrapping: text::Wrapping::default(),
                    },
                    Point::new(bounds.x + self.padding.left, bounds.center_y()),
                    if is_selected {
                        style.selected_text_color
                    } else {
                        style.text_color
                    },
                    *viewport
                );
            });
        }
    }
}

impl<'a, 'b, T, Message, Theme, Renderer> From<List<'a, 'b, T, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
    where
        T: ToString + Clone,
        Message: 'a,
        Theme: 'a + Catalog,
        Renderer: 'a + text::Renderer + geometry::Renderer,
        'b: 'a
{
    fn from(list: List<'a, 'b, T, Message, Theme, Renderer>) -> Self {
        Element::new(list)
    }
}

/// The appearance of a [`CustomMenu`].
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    /// The [`DynamicBackground`] of the menu.
    pub background: DynamicBackground,
    /// The [`DynamicBorder`] of the menu.
    pub border: DynamicBorder,
    /// The text [`Color`] of the menu.
    pub text_color: Color,
    /// The text [`Color`] of a selected option in the menu.
    pub selected_text_color: Color,
    /// The background [`Color`] of a selected option in the menu.
    pub selected_background: DynamicBackground,
    /// The [`Shadow`] of the menu.
    pub shadow: Shadow,
    /// Whether or not the menu should snap to the pixel grid
    pub snap: bool,
}

/// The theme catalog of a [`CustomMenu`].
pub trait Catalog: custom_scrollable::Catalog {
    /// The item class of the [`Catalog`].
    type Class<'a>;

    /// The default class produced by the [`Catalog`].
    fn default<'a>() -> <Self as Catalog>::Class<'a>;

    /// The default class for the scrollable of the [`CustomMenu`].
    fn default_scrollable<'a>() -> <Self as custom_scrollable::Catalog>::Class<'a> {
        <Self as custom_scrollable::Catalog>::default()
    }

    /// The [`Style`] of a class with the given status.
    fn style(&self, class: &<Self as Catalog>::Class<'_>) -> Style;
}

/// A styling function for a [`CustomMenu`].
pub type StyleFn<'a, Theme> = Box<dyn (Fn(&Theme) -> Style) + 'a>;

impl Catalog for Theme {
    type Class<'a> = StyleFn<'a, Self>;

    fn default<'a>() -> StyleFn<'a, Self> {
        Box::new(default)
    }

    fn style(&self, class: &StyleFn<'_, Self>) -> Style {
        class(self)
    }
}

/// The default style of the list of a [`CustomMenu`].
pub fn default(theme: &Theme) -> Style {
    Style {
        background: DynamicBackground::Normal(theme.content_background.into()),
        border: theme.menu_border.clone().unwrap_or_else(|| theme.default_border.clone()),
        text_color: theme.text_color,
        selected_text_color: theme.content_background,
        selected_background: theme.selection_color.into(),
        shadow: Shadow::default(),
        snap: theme.snap,
    }
}
