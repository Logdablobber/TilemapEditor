use std::sync::LazyLock;

use iced::{
    Background,
    Border,
    Color,
    Font,
    Shadow,
    theme,
    widget::{ checkbox, container, float, pane_grid, svg, text, text_input },
};

use crate::{
    ASSETS,
    brush::tile_brush::DynamicIcon,
    utils::globals,
    widgets::primitives::{
        custom_container::{ DitheredBackground, DynamicBackground, DynamicBorder, LayeredBorder },
        custom_scrollable::ScrollButtons,
    },
};

// TODO: Add defaults as docstrings
#[derive(Default, Clone, Debug)]
pub struct Theme {
    pub mode: theme::Mode,
    pub name: &'static str,

    pub font: Font,

    pub icon_spacing: f32,

    pub light_background: Color,
    pub background: Color,
    pub dark_background: Color,

    pub content_background: Color,

    pub text_color: Color,
    pub secondary_text_color: Color,

    pub primary_color: Color,
    pub secondary_color: Color,

	pub selection_color: Color,

    pub default_border: DynamicBorder,

    pub inset_border: Option<DynamicBorder>,
    pub extruded_border: Option<DynamicBorder>,
    pub extruded_border2: Option<DynamicBorder>,
    pub inset_content_border: Option<DynamicBorder>,

    pub menu_border: Option<DynamicBorder>,

    pub button_border: Option<DynamicBorder>,
    pub button_disabled_border: Option<DynamicBorder>,
    pub button_hovered_border: Option<DynamicBorder>,
    pub button_pressed_border: Option<DynamicBorder>,

    pub scroll_area_border: Option<DynamicBorder>,
    pub scrollbar_background: Option<DynamicBackground>,
    pub scroller_border: Option<DynamicBorder>,
    // defaults to
    pub autoscroll_border: Option<DynamicBorder>,
    pub scrollbar_width: f32,
    /// defaults to scrollbar_width
    pub scroller_width: Option<f32>,

    pub scroll_buttons: Option<ScrollButtons>,
    pub scroll_buttons_size: Option<f32>,
}

impl theme::Base for Theme {
    fn default(_preference: theme::Mode) -> Self {
        WIN95THEME.clone()
    }

    fn mode(&self) -> theme::Mode {
        self.mode
    }

    fn base(&self) -> theme::Style {
        theme::Style {
            background_color: self.background,
            text_color: self.text_color,
        }
    }

    fn palette(&self) -> Option<theme::Palette> {
        Some(theme::Palette {
            background: self.background,
            text: self.text_color,
            primary: self.primary_color,
            success: self.primary_color,
            warning: self.secondary_color,
            danger: self.secondary_color,
        })
    }

    fn name(&self) -> &str {
        self.name
    }
}

impl container::Catalog for Theme {
    type Class<'a> = container::StyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(container::transparent)
    }

    fn style(&self, class: &Self::Class<'_>) -> container::Style {
        class(self)
    }
}

impl svg::Catalog for Theme {
    type Class<'a> = svg::StyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(|_theme, _status| svg::Style::default())
    }

    fn style(&self, class: &Self::Class<'_>, status: svg::Status) -> svg::Style {
        class(self, status)
    }
}

impl text::Catalog for Theme {
    type Class<'a> = text::StyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(|_theme| text::Style::default())
    }

    fn style(&self, class: &Self::Class<'_>) -> text::Style {
        class(self)
    }
}

impl float::Catalog for crate::Theme {
    type Class<'a> = float::StyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(|_| float::Style::default())
    }

    fn style(&self, class: &Self::Class<'_>) -> float::Style {
        class(self)
    }
}

pub type PaneGridStyleFn<'a, Theme> = Box<dyn (Fn(&Theme) -> pane_grid::Style) + 'a>;

impl pane_grid::Catalog for Theme {
    type Class<'a> = PaneGridStyleFn<'a, Self>;

    fn default<'a>() -> PaneGridStyleFn<'a, Self> {
        Box::new(pane_grid_default)
    }

    fn style(&self, class: &PaneGridStyleFn<'_, Self>) -> pane_grid::Style {
        class(self)
    }
}

// TODO: Re-theme
/// The default style of a [`PaneGrid`].
pub fn pane_grid_default(theme: &Theme) -> pane_grid::Style {
    pane_grid::Style {
        hovered_region: pane_grid::Highlight {
            background: Background::Color(Color {
                a: 0.5,
                ..theme.background
            }),
            border: Border {
                width: 2.0,
                color: theme.dark_background,
                radius: (0.0).into(),
            },
        },
        hovered_split: pane_grid::Line {
            color: theme.dark_background,
            width: 2.0,
        },
        picked_split: pane_grid::Line {
            color: theme.dark_background,
            width: 2.0,
        },
    }
}

pub type TextInputStyleFn<'a, Theme> = Box<
    dyn (Fn(&Theme, text_input::Status) -> text_input::Style) + 'a
>;

impl text_input::Catalog for Theme {
    type Class<'a> = TextInputStyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(text_input_default)
    }

    fn style(&self, class: &Self::Class<'_>, status: text_input::Status) -> text_input::Style {
        class(self, status)
    }
}

/// The default style of a [`TextInput`].
pub fn text_input_default(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let active = text_input::Style {
        background: Background::Color(theme.content_background),
        border: Border::default(),
        icon: theme.text_color,
        placeholder: theme.secondary_text_color,
        value: theme.text_color,
        selection: theme.primary_color,
    };

    match status {
        | text_input::Status::Active
        | text_input::Status::Hovered
        | text_input::Status::Focused { is_hovered: _ } => active,
        text_input::Status::Disabled =>
            text_input::Style {
                background: Background::Color(theme.background),
                value: active.placeholder,
                placeholder: theme.text_color,
                ..active
            },
    }
}

pub type CheckBoxStyleFn<'a, Theme> = Box<
    dyn (Fn(&Theme, checkbox::Status) -> checkbox::Style) + 'a
>;

impl checkbox::Catalog for Theme {
    type Class<'a> = CheckBoxStyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(checkbox_primary)
    }

    fn style(&self, class: &Self::Class<'_>, status: checkbox::Status) -> checkbox::Style {
        class(self, status)
    }
}

// TODO: Make a custom checkbox for borders
/// A primary checkbox; denoting a main toggle.
pub fn checkbox_primary(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    match status {
        checkbox::Status::Active { is_checked: _ } =>
            checkbox::Style {
                background: theme.background.into(),
                icon_color: theme.text_color,
                border: Border::default()
                    .width(globals::PIXEL_SIZE * 2.0)
                    .color(theme.dark_background),
                text_color: Some(theme.text_color),
            },
        checkbox::Status::Hovered { is_checked: _ } =>
            checkbox::Style {
                background: theme.background.into(),
                icon_color: theme.text_color,
                border: Border::default()
                    .width(globals::PIXEL_SIZE * 2.0)
                    .color(theme.dark_background),
                text_color: Some(theme.text_color),
            },
        checkbox::Status::Disabled { is_checked: _ } =>
            checkbox::Style {
                background: theme.background.into(),
                icon_color: theme.secondary_text_color,
                border: Border::default()
                    .width(globals::PIXEL_SIZE * 2.0)
                    .color(theme.dark_background),
                text_color: Some(theme.secondary_text_color),
            },
    }
}

pub static WIN95THEME: LazyLock<Theme> = LazyLock::new(|| {
    let default_border = DynamicBorder::Layered(
        vec![
            LayeredBorder {
                top_left: Some(globals::WHITE),
                bottom_right: Some(globals::BLACK),
                width: globals::PIXEL_SIZE,
            },
            LayeredBorder {
                top_left: Some(globals::LIGHT_GRAY),
                bottom_right: Some(globals::DARK_GRAY),
                width: globals::PIXEL_SIZE,
            }
        ]
    );

    let inset_border = DynamicBorder::Layered(
        vec![LayeredBorder {
            top_left: Some(globals::DARK_GRAY),
            bottom_right: Some(globals::WHITE),
            width: globals::PIXEL_SIZE,
        }]
    );

    let extruded_border = DynamicBorder::Layered(
        vec![
            LayeredBorder {
                top_left: Some(globals::WHITE),
                bottom_right: Some(globals::BLACK),
                width: globals::PIXEL_SIZE,
            },
            LayeredBorder {
                top_left: Some(globals::LIGHT_GRAY),
                bottom_right: Some(globals::DARK_GRAY),
                width: globals::PIXEL_SIZE,
            }
        ]
    );

    let extruded_border2 = DynamicBorder::Layered(
        vec![
            LayeredBorder {
                top_left: Some(globals::GRAY),
                bottom_right: Some(globals::BLACK),
                width: globals::PIXEL_SIZE,
            },
            LayeredBorder {
                top_left: Some(globals::WHITE),
                bottom_right: Some(globals::DARK_GRAY),
                width: globals::PIXEL_SIZE,
            }
        ]
    );

    let button_border = DynamicBorder::Layered(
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
            }
        ]
    );

    Theme {
        name: "Windows 95",
        mode: theme::Mode::Light,

        font: Font::with_name("W95FA"),

        icon_spacing: 0.0,

        light_background: Color::from_rgb8(223, 223, 223), // Light Gray
        background: Color::from_rgb8(192, 192, 192), // Gray
        dark_background: Color::from_rgb8(127, 127, 127), // Dark Gray

        content_background: Color::from_rgb8(255, 255, 255), // White

        text_color: Color::from_rgb8(0, 0, 0), // Black
        secondary_text_color: Color::from_rgb8(127, 127, 127), // Dark Gray

        primary_color: Color::from_rgb8(0, 128, 128), // Teal
        secondary_color: Color::from_rgb8(0, 0, 128), // Blue

		selection_color: Color::from_rgb8(0, 0, 128), // Blue

        default_border: default_border,

        inset_border: Some(inset_border),

        extruded_border: Some(extruded_border),
        extruded_border2: Some(extruded_border2.clone()),

        inset_content_border: Some(
            DynamicBorder::Layered(
                vec![
                    LayeredBorder {
                        top_left: Some(globals::DARK_GRAY),
                        bottom_right: Some(globals::WHITE),
                        width: globals::PIXEL_SIZE,
                    },
                    LayeredBorder {
                        top_left: Some(globals::BLACK),
                        bottom_right: Some(globals::GRAY),
                        width: globals::PIXEL_SIZE,
                    }
                ]
            )
        ),

        menu_border: Some(
            DynamicBorder::Layered(
                vec![LayeredBorder {
                    top_left: Some(globals::BLACK),
                    bottom_right: Some(globals::BLACK),
                    width: globals::PIXEL_SIZE,
                }]
            )
        ),

        button_border: Some(button_border.clone()),
        button_hovered_border: Some(button_border.clone()),
        button_pressed_border: Some(
            DynamicBorder::Layered(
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
                    }
                ]
            )
        ),
        button_disabled_border: Some(
            DynamicBorder::Layered(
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
                    }
                ]
            )
        ),

        scroll_area_border: Some(DynamicBorder::None),
        scrollbar_background: Some(
            DynamicBackground::Dithered(DitheredBackground {
                background: globals::WHITE,
                dither_color: globals::GRAY,
                dither_size: globals::PIXEL_SIZE,
            })
        ),
        scroller_border: Some(extruded_border2.clone()),
        autoscroll_border: Some(DynamicBorder::None),
        scrollbar_width: globals::PIXEL_SIZE * 16.0,
        scroller_width: Some(globals::PIXEL_SIZE * 16.0),

        scroll_buttons: Some(ScrollButtons {
            background: globals::GRAY.into(),
            border: extruded_border2,
            shadow: Shadow::default(),
            icon: globals::BLACK,
            scroll_image: DynamicIcon::Svg(ASSETS.svgs["win95-scroll"].clone()),
            bottom_image: Some(DynamicIcon::Svg(ASSETS.svgs["win95-scroll-down"].clone())),
        }),
        scroll_buttons_size: Some(globals::PIXEL_SIZE * 16.0),
    }
});
