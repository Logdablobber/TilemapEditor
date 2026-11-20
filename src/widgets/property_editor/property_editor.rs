use std::{ f32::consts::PI, rc::Rc };

use iced::{
    Length,
    Radians,
    Rotation,
    alignment::{ Horizontal, Vertical },
    widget::{ Space, checkbox, column, container, row, svg, text, text_input, image },
};

use crate::{
    ASSETS,
    Message,
    theme::Theme,
    utils::{ file::pick_file, funcs::{ is_float, is_int, is_uint }, globals },
    widgets::{
        primitives::{
            custom_container::{ extruded_container, inset_container2 },
            custom_scrollable::custom_scrollable,
            default_button::{ DefaultButton, default_button },
        },
        property_editor::property::{ Property, PropertyGroup, PropertyType },
    },
};

pub fn view(
    property_groups: Option<Vec<PropertyGroup>>,
    theme: &Theme
) -> iced::Element<'static, Message, Theme, iced::Renderer> {
    if let Some(properties) = property_groups {
        return custom_scrollable(
            column(
                properties
                    .into_iter()
                    .map(|v| view_group(v, theme))
                    .collect::<Vec<_>>()
            ),
            theme
        ).into();
    }

    Space::new().into()
}

fn view_group(
    group: PropertyGroup,
    theme: &Theme
) -> iced::Element<'static, Message, Theme, iced::Renderer> {
    column([
        extruded_container(
            row![
                container(text(group.name))
                    .padding([3.0, 5.0])
                    .align_x(Horizontal::Left)
                    .width(Length::Fill),
                container(
                    DefaultButton::new(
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
                    ).on_press((group.on_open_toggled)())
                )
                    .padding(globals::PIXEL_SIZE * 2.0)
                    .style(container::transparent)
                    .align_x(Horizontal::Right)
                    .align_y(Vertical::Center)
            ],
            theme
        )
            .align_x(Horizontal::Center)
            .width(Length::Fill)
            .into(),
        if group.open {
            column(
                group.properties
                    .into_iter()
                    .map(|property| view_property(property, theme))
                    .collect::<Vec<_>>()
            ).into()
        } else {
            Space::new().height(5.0).into()
        },
    ]).into()
}

fn view_property(
    property: Property,
    theme: &Theme
) -> iced::Element<'static, Message, Theme, iced::Renderer> {
    column![
        Space::new().height(2.0),
        row![
            container(text(property.name.clone())).align_left(Length::Fill),
            container(get_property_input(property, theme)).align_right(Length::Fill)
        ],
        Space::new().height(2.0)
    ].into()
}

fn get_property_input(
    mut property: Property,
    theme: &Theme
) -> iced::Element<'static, Message, Theme, iced::Renderer> {
    match property.value {
        PropertyType::String(ref value) => {
            let function = property.on_modified.take().map(|function| {
                move |new_value: String| { function(PropertyType::String(new_value)) }
            });

            inset_container2(
                text_input("Enter value...", value.as_str())
                    .on_input_maybe(function)
                    .font(globals::FONT),
                theme
            ).into()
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

            inset_container2(
                text_input("Enter value...", value.as_str())
                    .on_input_maybe(function)
                    .font(globals::FONT),
                theme
            ).into()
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

            inset_container2(
                text_input("Enter value...", value.as_str())
                    .on_input_maybe(function)
                    .font(globals::FONT),
                theme
            ).into()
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

            inset_container2(
                text_input("Enter value...", value.as_str())
                    .on_input_maybe(function)
                    .font(globals::FONT),
                theme
            ).into()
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

            row([
                inset_container2(
                    text_input("...", value1.as_str())
                        .on_input_maybe(
                            function.clone().map(|func| {
                                let old_value = value2.clone();

                                move |new_value| { func(new_value, old_value.clone()) }
                            })
                        )
                        .font(globals::FONT)
                        .width(Length::FillPortion(1)),
                    theme
                ).into(),
                text(" , ").width(Length::Shrink).into(),
                inset_container2(
                    text_input("...", value2.as_str())
                        .on_input_maybe(
                            function.clone().map(|func| {
                                let old_value = value1.clone();

                                move |new_value| { func(new_value, old_value.clone()) }
                            })
                        )
                        .font(globals::FONT)
                        .width(Length::FillPortion(1)),
                    theme
                ).into(),
            ]).into()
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

            row([
                inset_container2(
                    text_input("...", value1.as_str())
                        .on_input_maybe(
                            function.clone().map(|func| {
                                let old_value = value2.clone();

                                move |new_value| { func(new_value, old_value.clone()) }
                            })
                        )
                        .font(globals::FONT)
                        .width(Length::FillPortion(1)),
                    theme
                ).into(),
                text(" x ").width(Length::Shrink).into(),
                inset_container2(
                    text_input("...", value2.as_str())
                        .on_input_maybe(
                            function.clone().map(|func| {
                                let old_value = value1.clone();

                                move |new_value| { func(new_value, old_value.clone()) }
                            })
                        )
                        .font(globals::FONT)
                        .width(Length::FillPortion(1)),
                    theme
                ).into(),
            ]).into()
        }
        PropertyType::File(ref path, ref constraints) => {
            let constraints_clone = constraints.clone();

            row([
                inset_container2(
                    text_input(
                        "Select File",
                        &path
                            .clone()
                            .map(|file| file.to_str().unwrap().to_owned())
                            .unwrap_or_default()
                    )
                        .font(globals::FONT)
                        .width(Length::FillPortion(3)),
                    theme
                ).into(),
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
