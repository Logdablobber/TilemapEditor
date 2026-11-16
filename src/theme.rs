use std::sync::LazyLock;

use iced::{ Background, Border, Color, Font, theme, widget::{container, float, pane_grid, svg, text} };

use crate::{
    utils::globals,
    widgets::primitives::custom_container::{ DynamicBorder, LayeredBorder },
};

#[derive(Default, Clone)]
pub struct Theme {
    pub mode: theme::Mode,
    pub name: &'static str,

    pub font: Font,

    pub light_background: Color,
    pub background: Color,
    pub dark_background: Color,

    pub content_background: Color,

    pub text_color: Color,
    pub secondary_text_color: Color,

    pub primary_color: Color,
    pub secondary_color: Color,

    pub default_border: DynamicBorder,

    pub inset_border: Option<DynamicBorder>,
    pub extruded_border: Option<DynamicBorder>,
    pub extruded_border2: Option<DynamicBorder>,
    pub inset_content_container: Option<DynamicBorder>,

    pub button_border: Option<DynamicBorder>,
    pub button_disabled_border: Option<DynamicBorder>,
    pub button_hovered_border: Option<DynamicBorder>,
    pub button_pressed_border: Option<DynamicBorder>,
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

pub type PaneGridStyleFn<'a, Theme> = Box<dyn Fn(&Theme) -> pane_grid::Style + 'a>;

impl pane_grid::Catalog for Theme {
    type Class<'a> = PaneGridStyleFn<'a, Self>;

    fn default<'a>() -> PaneGridStyleFn<'a, Self> {
        Box::new(default)
    }

    fn style(&self, class: &PaneGridStyleFn<'_, Self>) -> pane_grid::Style {
        class(self)
    }
}

// TODO: Re-theme
/// The default style of a [`PaneGrid`].
pub fn default(theme: &Theme) -> pane_grid::Style {

    pane_grid::Style {
        hovered_region: pane_grid::Highlight {
            background: Background::Color(Color {
                a: 0.5,
                ..theme.background
            }),
            border: Border {
                width: 2.0,
                color: theme.dark_background,
                radius: 0.0.into(),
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

pub static WIN95THEME: LazyLock<Theme> = LazyLock::new(|| Theme {
    name: "Windows 95",
    mode: theme::Mode::Light,

    font: Font::with_name("W95FA"),

    light_background: Color::from_rgb8(223, 223, 223), // Light Gray
    background: Color::from_rgb8(192, 192, 192), // Gray
    dark_background: Color::from_rgb8(127, 127, 127), // Dark Gray

    content_background: Color::from_rgb8(255, 255, 255), // White

    text_color: Color::from_rgb8(0, 0, 0), // Black
    secondary_text_color: Color::from_rgb8(127, 127, 127), // Dark Gray

    primary_color: Color::from_rgb8(0, 128, 128), // Teal
    secondary_color: Color::from_rgb8(0, 0, 128), // Blue

    default_border: DynamicBorder::Layered(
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
    ),

    inset_border: Some(
        DynamicBorder::Layered(
            vec![LayeredBorder {
                top_left: Some(globals::DARK_GRAY),
                bottom_right: Some(globals::WHITE),
                width: globals::PIXEL_SIZE,
            }]
        )
    ),

    extruded_border: Some(
        DynamicBorder::Layered(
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
        )
    ),
    extruded_border2: Some(
        DynamicBorder::Layered(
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
        )
    ),

    inset_content_container: Some(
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

    button_border: Some(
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
    button_hovered_border: Some(
        DynamicBorder::Layered(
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
                }
            ]
        )
    ),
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
});
