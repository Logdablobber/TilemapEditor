use iced::{
    Color,
    Element,
    Event,
    Length,
    Padding,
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
    mouse,
    touch,
    widget::button::{ self, Status },
    window,
};

use crate::{ utils::globals, widgets::primitives::custom_container::{ self, DynamicBorder, LayeredBorder } };

pub struct DefaultButton<'a, Message, Theme, Renderer>
    where
        Message: Clone + 'a,
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a,
        Theme: iced::theme::Base + 'a {
    content: Element<'a, Message, Theme, Renderer>,
    on_press: Option<OnPress<'a, Message>>,
    width: Length,
    height: Length,
    padding: Padding,
    clip: bool,
    text_color: Option<Color>,
    override_pressed: bool,
    status: Option<button::Status>,
}

enum OnPress<'a, Message> {
    Direct(Message),
    Closure(Box<dyn (Fn() -> Message) + 'a>),
}

impl<Message: Clone> OnPress<'_, Message> {
    fn get(&self) -> Message {
        match self {
            OnPress::Direct(message) => message.clone(),
            OnPress::Closure(f) => f(),
        }
    }
}

impl<'a, Message, Theme, Renderer> DefaultButton<'a, Message, Theme, Renderer>
    where
        Message: Clone + 'a,
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a,
        Theme: iced::theme::Base + 'a
{
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        let content = content.into();
        let size = content.as_widget().size_hint();

        DefaultButton {
            content,
            on_press: None,
            width: size.width.fluid(),
            height: size.height.fluid(),
            padding: Padding::new(globals::PIXEL_SIZE * 4.0),
            clip: false,
            text_color: None,
            override_pressed: false,
            status: None,
        }
    }

    /// Sets the width of the [`CustomButton`].
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height of the [`CustomButton`].
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets the [`Padding`] of the [`CustomButton`].
    pub fn padding<P: Into<Padding>>(mut self, padding: P) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the message that will be produced when the [`CustomButton`] is pressed.
    ///
    /// Unless `on_press` is called, the [`CustomButton`] will be disabled.
    pub fn on_press(mut self, on_press: Message) -> Self {
        self.on_press = Some(OnPress::Direct(on_press));
        self
    }

    /// Sets the message that will be produced when the [`CustomButton`] is pressed.
    ///
    /// This is analogous to [`Button::on_press`], but using a closure to produce
    /// the message.
    ///
    /// This closure will only be called when the [`CustomButton`] is actually pressed and,
    /// therefore, this method is useful to reduce overhead if creating the resulting
    /// message is slow.
    pub fn on_press_with(mut self, on_press: impl (Fn() -> Message) + 'a) -> Self {
        self.on_press = Some(OnPress::Closure(Box::new(on_press)));
        self
    }

    /// Sets the message that will be produced when the [`CustomButton`] is pressed,
    /// if `Some`.
    ///
    /// If `None`, the [`CustomButton`] will be disabled.
    pub fn on_press_maybe(mut self, on_press: Option<Message>) -> Self {
        self.on_press = on_press.map(OnPress::Direct);
        self
    }

    /// Sets whether the contents of the [`CustomButton`] should be clipped on
    /// overflow.
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = Some(color);
        self
    }

    pub fn override_pressed(mut self, value: bool) -> Self {
        self.override_pressed = value;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct State {
    is_pressed: bool,
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for DefaultButton<'a, Message, Theme, Renderer>
    where
        Message: 'a + Clone,
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer,
        Theme: iced::theme::Base
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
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
        layout::padded(limits, self.width, self.height, self.padding, |limits| {
            self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
        })
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation
    ) {
        operation.container(None, layout.bounds());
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
        viewport: &Rectangle
    ) {
        self.content
            .as_widget_mut()
            .update(
                &mut tree.children[0],
                event,
                layout.children().next().unwrap(),
                cursor,
                renderer,
                clipboard,
                shell,
                viewport
            );

        if shell.is_event_captured() {
            return;
        }

        match event {
            | Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if self.on_press.is_some() {
                    let bounds = layout.bounds();

                    if cursor.is_over(bounds) {
                        let state = tree.state.downcast_mut::<State>();

                        state.is_pressed = true;

                        shell.capture_event();
                    }
                }
            }
            | Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                if let Some(on_press) = &self.on_press {
                    let state = tree.state.downcast_mut::<State>();

                    if state.is_pressed {
                        state.is_pressed = false;

                        let bounds = layout.bounds();

                        if cursor.is_over(bounds) {
                            shell.publish(on_press.get());
                        }

                        shell.capture_event();
                    }
                }
            }
            Event::Touch(touch::Event::FingerLost { .. }) => {
                let state = tree.state.downcast_mut::<State>();

                state.is_pressed = false;
            }
            _ => {}
        }

        let current_status = if self.on_press.is_none() {
            Status::Disabled
        } else if cursor.is_over(layout.bounds()) {
            let state = tree.state.downcast_ref::<State>();

            if state.is_pressed {
                Status::Pressed
            } else {
                Status::Hovered
            }
        } else {
            Status::Active
        };

        if let Event::Window(window::Event::RedrawRequested(_now)) = event {
            self.status = Some(current_status);
        } else if self.status.is_some_and(|status| status != current_status) {
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle
    ) {
        let bounds = layout.bounds();
        let content_layout = layout.children().next().unwrap();

        if let Some(clipped_viewport) = bounds.intersection(viewport) {
            let borders = if self.override_pressed {
                vec![
                    LayeredBorder {
                        top_left: Some(globals::BLACK),
                        bottom_right: Some(globals::WHITE),
                        width: globals::PIXEL_SIZE,
                    },
                    LayeredBorder {
                        top_left: Some(globals::DARK_GRAY),
                        bottom_right: Some(globals::GRAY),
                        width: globals::PIXEL_SIZE,
                    },
                ]
            } else {
                match self.status {
                    Some(button::Status::Active | button::Status::Disabled) =>
                        vec![
                            LayeredBorder {
                                top_left: Some(globals::WHITE),
                                bottom_right: Some(globals::BLACK),
                                width: globals::PIXEL_SIZE,
                            },
                            LayeredBorder {
                                top_left: None,
                                bottom_right: Some(globals::DARK_GRAY),
                                width: globals::PIXEL_SIZE,
                            },
                        ],
                    Some(button::Status::Hovered) =>
                        vec![
                            LayeredBorder {
                                top_left: Some(globals::BLACK),
                                bottom_right: Some(globals::BLACK),
                                width: globals::PIXEL_SIZE,
                            },
                            LayeredBorder {
                                top_left: Some(globals::WHITE),
                                bottom_right: Some(globals::BLACK),
                                width: globals::PIXEL_SIZE,
                            },
                            LayeredBorder {
                                top_left: None,
                                bottom_right: Some(globals::DARK_GRAY),
                                width: globals::PIXEL_SIZE,
                            },
                        ],
                    Some(button::Status::Pressed) =>
                        vec![
                            LayeredBorder {
                                top_left: Some(globals::BLACK),
                                bottom_right: Some(globals::WHITE),
                                width: globals::PIXEL_SIZE,
                            },
                            LayeredBorder {
                                top_left: Some(globals::DARK_GRAY),
                                bottom_right: Some(globals::GRAY),
                                width: globals::PIXEL_SIZE,
                            },
                        ],
                    None => vec![],
                }
            };

            let clipped_rect = custom_container::draw_borders(
                renderer,
                &clipped_viewport,
                &bounds,
                theme.palette().unwrap().background,
                &DynamicBorder::Layered(borders)
            );

            renderer.with_layer(if self.clip { clipped_rect } else { *viewport }, |renderer| {
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    &(renderer::Style {
                        text_color: self.text_color.unwrap_or(style.text_color),
                    }),
                    content_layout,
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

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer
    ) -> mouse::Interaction {
        let is_mouse_over = cursor.is_over(layout.bounds());

        if is_mouse_over && self.on_press.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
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
            .overlay(
                &mut tree.children[0],
                layout.children().next().unwrap(),
                renderer,
                viewport,
                translation
            )
    }
}

impl<'a, Message, Theme, Renderer> Into<Element<'a, Message, Theme, Renderer>>
    for DefaultButton<'a, Message, Theme, Renderer>
    where
        Message: Clone + 'a,
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer + 'a,
        Theme: iced::theme::Base + 'a
{
    fn into(self) -> Element<'a, Message, Theme, Renderer> {
        Element::new(self)
    }
}

pub fn default_button<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>
)
    -> DefaultButton<'a, Message, Theme, Renderer>
    where
        Message: Clone + 'a,
        Theme: iced::theme::Base,
        Renderer: iced::advanced::Renderer + iced::advanced::graphics::geometry::Renderer
{
    DefaultButton::new(content)
}