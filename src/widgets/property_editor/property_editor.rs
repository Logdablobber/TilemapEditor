use std::{ f32::consts::PI, rc::Rc };

use iced::{
    Border, Color, Element, Length, Radians, Rotation, Shadow, alignment::{ Horizontal, Vertical }, widget::{
        self, Button, Space, checkbox, column, container, image, row, scrollable, svg, text, text_input,
    },
};

use crate::{
    ASSETS,
    Message,
    utils::{ file::pick_file, funcs::{ is_float, is_int, is_uint }, globals },
    widgets::{
        primitives::{ default_button::default_button },
        property_editor::property::{ Property, PropertyGroup, PropertyType },
    },
};

pub fn view(
    property_groups: Option<Vec<PropertyGroup>>
) -> iced::Element<'static, Message, iced::Theme, iced::Renderer> {
    if let Some(properties) = property_groups {
        return scrollable(
            column(
                properties
                    .into_iter()
                    .map(|v| view_group(v))
                    .collect::<Vec<_>>()
            )
        ).into();
    }

    Space::new().into()
}

fn view_group(
    group: PropertyGroup
) -> iced::Element<'static, Message, iced::Theme, iced::Renderer> {
    column![
        container(
            row![
                container(text(group.name))
                    .padding([3.0, 5.0])
                    .align_x(Horizontal::Left)
                    .width(Length::Fill),
                container(
                    Button::new(
                        svg(ASSETS.svgs["angle-right"].clone())
                            .rotation(
                                if group.open {
                                    Rotation::Floating(Radians(0.5 * PI))
                                } else {
                                    Rotation::Floating(Radians(1.5 * PI))
                                }
                            )
                            .height(Length::Fixed(7.0))
                            .width(Length::Shrink)
                    )
                        .style(|_, _| {
                            widget::button::Style {
                                background: None,
                                text_color: Color::TRANSPARENT,
                                border: Border::default(),
                                shadow: Shadow::default(),
                                snap: false,
                            }
                        })
                        .on_press((group.on_open_toggled)())
                )
                    .style(container::transparent)
                    .align_x(Horizontal::Right)
                    .align_y(Vertical::Center)
            ]
        )
            .align_x(Horizontal::Center)
            .width(Length::Fill)
            .style(|theme: &iced::Theme| {
                container::Style {
                    background: Some(theme.extended_palette().background.stronger.color.into()),
                    border: Border::default()
                        .color(theme.extended_palette().background.weakest.color)
                        .width(1.0),
                    ..Default::default()
                }
            }),
        if group.open {
            column(
                group.properties
                    .into_iter()
                    .map(|property| view_property(property))
                    .collect::<Vec<_>>()
            ).into()
        } else {
            Into::<Element<'_, Message>>::into(Space::new().height(5.0))
        }
    ].into()
}

fn view_property(
    property: Property
) -> iced::Element<'static, Message, iced::Theme, iced::Renderer> {
    column![
        Space::new().height(2.0),
        row![
            container(text(property.name.clone())).align_left(Length::Fill),
            container(get_property_input(property)).align_right(Length::Fill)
        ],
        Space::new().height(2.0)
    ].into()
}

fn get_property_input(
    mut property: Property
) -> iced::Element<'static, Message, iced::Theme, iced::Renderer> {
    match property.value {
        PropertyType::String(ref value) => {
            let function = property.on_modified.take().map(|function| {
                move |new_value: String| { function(PropertyType::String(new_value)) }
            });

            text_input("Enter value...", value.as_str())
                .on_input_maybe(function)
                .font(globals::FONT)
                .into()
        }
        PropertyType::Bool(ref value) => {
            let function = property.on_modified.take().map(|function| {
                move |new_value: bool| { function(PropertyType::Bool(new_value)) }
            });

            checkbox(*value).on_toggle_maybe(function).into()
        }
        PropertyType::Float(ref value) => {
            let function = property.on_modified.take().map(|function| {
                move |new_value: String| {
                    if is_float(&new_value) {
                        return function(PropertyType::Float(new_value));
                    }
                    Message::None
                }
            });

            text_input("Enter value...", value.as_str())
                .on_input_maybe(function)
                .font(globals::FONT)
                .into()
        }
        PropertyType::Int(ref value) => {
            let function = property.on_modified.take().map(|function| {
                move |new_value: String| {
                    if is_int(&new_value) {
                        return function(PropertyType::Int(new_value));
                    }
                    Message::None
                }
            });

            text_input("Enter value...", value.as_str())
                .on_input_maybe(function)
                .font(globals::FONT)
                .into()
        }
        PropertyType::Uint(ref value) => {
            let function = property.on_modified.take().map(|function| {
                move |new_value: String| {
                    if is_uint(&new_value) {
                        return function(PropertyType::Uint(new_value));
                    }
                    Message::None
                }
            });

            text_input("Enter value...", value.as_str())
                .on_input_maybe(function)
                .font(globals::FONT)
                .into()
        }
        PropertyType::Point(ref value1, ref value2) => {
            let function = property.on_modified.map(|function| {
                Rc::new(move |new_value1: String, new_value2: String| {
                    if is_uint(&new_value1) && is_uint(&new_value2) {
                        return function(PropertyType::Point(new_value1, new_value2));
                    }
                    Message::None
                })
            });

            row![
                text_input("...", value1.as_str())
                    .on_input_maybe(
                        function.clone().map(|func| {
                            let old_value = value2.clone();

                            move |new_value| { func(new_value, old_value.clone()) }
                        })
                    )
                    .font(globals::FONT)
                    .width(Length::FillPortion(1)),
                text(" , ").width(Length::Shrink),
                text_input("...", value2.as_str())
                    .on_input_maybe(
                        function.clone().map(|func| {
                            let old_value = value1.clone();

                            move |new_value| { func(new_value, old_value.clone()) }
                        })
                    )
                    .font(globals::FONT)
                    .width(Length::FillPortion(1))
            ].into()
        }
        PropertyType::Size(ref value1, ref value2) => {
            let function = property.on_modified.map(|function| {
                Rc::new(move |new_value1: String, new_value2: String| {
                    if is_uint(&new_value1) && is_uint(&new_value2) {
                        return function(PropertyType::Point(new_value1, new_value2));
                    }
                    Message::None
                })
            });

            row![
                text_input("...", value1.as_str())
                    .on_input_maybe(
                        function.clone().map(|func| {
                            let old_value = value2.clone();

                            move |new_value| { func(new_value, old_value.clone()) }
                        })
                    )
                    .font(globals::FONT)
                    .width(Length::FillPortion(1)),
                text(" x ").width(Length::Shrink),
                text_input("...", value2.as_str())
                    .on_input_maybe(
                        function.clone().map(|func| {
                            let old_value = value1.clone();

                            move |new_value| { func(new_value, old_value.clone()) }
                        })
                    )
                    .font(globals::FONT)
                    .width(Length::FillPortion(1))
            ].into()
        }
        PropertyType::File(ref path, ref constraints) => {
            let constraints_clone = constraints.clone();

            row([
                text_input(
                    "Select File",
                    &path
                        .clone()
                        .map(|file| file.to_str().unwrap().to_owned())
                        .unwrap_or_default()
                )
                    .font(globals::FONT)
                    .width(Length::FillPortion(3))
                    .into(),
                default_button(svg(ASSETS.svgs["folder"].clone()))
                    .on_press_with(move || {
                        if let Some(on_modified) = &property.on_modified {
                            let file_maybe = pick_file(constraints_clone.clone());

                            if let Some(file) = file_maybe {
                                return on_modified(PropertyType::File(Some(file), vec![]));
                            }
                        }
                        Message::None
                    })
                    .into(),
            ]).into()
        }
        PropertyType::Image(ref value) => { image(value.as_ref()).width(Length::Fill).into() }
        PropertyType::None => { text("No value").into() }
    }
}
