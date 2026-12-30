use std::{ f32::consts::PI, rc::Rc };

use iced::{
    Length,
    Padding,
    Radians,
    Rotation,
    alignment::{ Horizontal, Vertical },
    widget::{ Space, checkbox, column, container, image, row, svg, text, text_input },
};

use crate::{
    ASSETS,
    Message,
    theme::Theme,
    utils::{ file::pick_file, funcs::{ is_float, is_int, is_uint }, globals, id::ID },
    widgets::{
        primitives::{
            custom_container::{
                custom_container,
                extruded_container,
                inset_content_container,
                transparent_content_container,
            },
            custom_scrollable::custom_scrollable,
            default_button::{ DefaultButton, default_button },
        },
        property_editor::property::{ Property, PropertyData, PropertyGroup, PropertyValue },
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
                    .map(|v| view_group(v))
                    .collect::<Vec<_>>()
            ),
            theme
        ).into();
    }

    Space::new().into()
}

fn view_group(mut group: PropertyGroup) -> iced::Element<'static, Message, Theme, iced::Renderer> {
    column([
        custom_container(
            row![
                container(text(group.name.to_string()))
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
                            .height(Length::Fixed(globals::PIXEL_SIZE * 12.0))
                            .width(Length::Shrink)
                    ).on_press(group.toggle_group_open())
                )
                    .padding(globals::PIXEL_SIZE * 2.0)
                    .style(container::transparent)
                    .align_x(Horizontal::Right)
                    .align_y(Vertical::Center)
            ]
                .align_y(Vertical::Center)
                .padding(Padding::default().right(globals::PIXEL_SIZE * 2.0))
        )
            .style(extruded_container)
            .align_x(Horizontal::Center)
            .width(Length::Fill)
            .into(),
        if group.open {
            column([
                column(
                    group.properties
                        .iter_mut()
                        .map(|property|
                            view_property(property, &group.name, group.editing_properties)
                        )
                        .collect::<Vec<_>>()
                ).into(),
                if group.is_extendable {
                    column![
                        Space::new().height(globals::PIXEL_SIZE * 8.0),
                        // TODO: make it so the user can add other types of properties
                        container(
                            default_button(
                                svg(
                                    ASSETS.svgs[
                                        if group.editing_properties {
                                            "plus-small"
                                        } else {
                                            "pencil"
                                        }
                                    ].clone()
                                ).width(globals::PIXEL_SIZE * 24.0)
                            )
                                .on_press_with(move || (
                                    if group.editing_properties {
                                        group.add_property(
                                            PropertyData::with_id(
                                                "Temp",
                                                ID::unique(),
                                                PropertyValue::Int("0".into()),
                                                true
                                            )
                                        )
                                    } else {
                                        group.enable_editing()
                                    }
                                ))
                                .width(Length::Shrink)
                        ).align_right(Length::Fill)
                    ].into()
                } else {
                    Space::new().into()
                },
            ]).into()
        } else {
            Space::new()
                .height(globals::PIXEL_SIZE * 8.0)
                .into()
        },
    ]).into()
}

fn view_property(
    property: &mut Property,
    group_name: &str,
    editing_property: bool
) -> iced::Element<'static, Message, Theme, iced::Renderer> {
    column![
        Space::new().height(2.0),
        if editing_property {
            row![
                container(
                    row![
                        container(
                            default_button(svg(ASSETS.svgs["cross-small"].clone()))
                                .width(globals::PIXEL_SIZE * 24.0)
                                .on_press_with(
                                    property
                                        .get_on_removed(group_name)
                                        .unwrap_or(
                                            Box::new(|| Message::None) as Box<
                                                dyn (Fn() -> Message) + Send + Sync + 'static
                                            >
                                        )
                                )
                        ).align_left(Length::Shrink),
                        container(
                            custom_container(
                                text_input("Enter name...", &property.name).on_input_maybe(
                                    property.get_on_renamed(group_name)
                                )
                            )
                                .style(transparent_content_container)
                                .clip(true)
                        ).align_left(Length::Fill)
                    ].align_y(Vertical::Center)
                ).align_left(Length::FillPortion(1)),
                container(get_property_input(property, editing_property)).align_right(Length::FillPortion(1))
            ].align_y(Vertical::Center)
        } else {
            row![
                container(text(property.name.to_string())).align_left(Length::Fill),
                container(get_property_input(property, editing_property)).align_right(Length::Fill)
            ].align_y(Vertical::Center)
        },
        Space::new().height(2.0)
    ].into()
}

fn get_property_input(
    property: &mut Property,
    override_disabled: bool
) -> iced::Element<'static, Message, Theme, iced::Renderer> {
    match property.value {
        PropertyValue::String(ref value) => {
            let function = if override_disabled {
                None
            } else {
                property
                    .get_on_modified()
                    .map(
                        |function| move |new_value: String|
                            function(PropertyValue::String(new_value.into_boxed_str()))
                    )
            };

            custom_container(text_input("Enter value...", &value).on_input_maybe(function))
                .style(transparent_content_container)
                .clip(true)
                .into()
        }
        PropertyValue::Bool(ref value) => {
            let function = if override_disabled {
                None
            } else {
                property
                    .get_on_modified()
                    .take()
                    .map(|function| move |new_value: bool| function(PropertyValue::Bool(new_value)))
            };

            checkbox(*value).on_toggle_maybe(function).into()
        }
        PropertyValue::Float(ref value) => {
            let function = if override_disabled {
                None
            } else {
                property.get_on_modified().map(|function| {
                    move |new_value: String| {
                        if is_float(&new_value) {
                            return function(PropertyValue::Float(new_value.into_boxed_str()));
                        }
                        Message::None
                    }
                })
            };

            custom_container(text_input("Enter value...", &value).on_input_maybe(function))
                .style(transparent_content_container)
                .clip(true)
                .into()
        }
        PropertyValue::Int(ref value) => {
            let function = if override_disabled {
                None
            } else {
                property.get_on_modified().map(|function| {
                    move |new_value: String| {
                        if is_int(&new_value) {
                            return function(PropertyValue::Int(new_value.into_boxed_str()));
                        }
                        Message::None
                    }
                })
            };

            custom_container(text_input("Enter value...", &value).on_input_maybe(function))
                .style(transparent_content_container)
                .clip(true)
                .into()
        }
        PropertyValue::Uint(ref value) => {
            let function = if override_disabled {
                None
            } else {
                property.get_on_modified().map(|function| {
                    move |new_value: String| {
                        if is_uint(&new_value) {
                            return function(PropertyValue::Uint(new_value.into_boxed_str()));
                        }
                        Message::None
                    }
                })
            };

            custom_container(text_input("Enter value...", &value).on_input_maybe(function))
                .style(inset_content_container)
                .clip(true)
                .into()
        }
        PropertyValue::Point(ref value1, ref value2) => {
            let function = if override_disabled {
                None
            } else {
                property.get_on_modified().map(|function| {
                    Rc::new(move |new_value1: String, new_value2: String| {
                        if is_uint(&new_value1) && is_uint(&new_value2) {
                            return function(
                                PropertyValue::Point(
                                    new_value1.into_boxed_str(),
                                    new_value2.into_boxed_str()
                                )
                            );
                        }
                        Message::None
                    })
                })
            };

            row([
                custom_container(
                    text_input("...", &value1)
                        .on_input_maybe(
                            function.clone().map(|func| {
                                let old_value = value2.clone();

                                move |new_value| func(new_value, old_value.to_string())
                            })
                        )
                        .width(Length::FillPortion(1))
                )
                    .style(transparent_content_container)
                    .clip(true)
                    .into(),
                text(" , ").width(Length::Shrink).into(),
                custom_container(
                    text_input("...", &value2)
                        .on_input_maybe(
                            function.clone().map(|func| {
                                let old_value = value1.clone();

                                move |new_value| func(new_value, old_value.to_string())
                            })
                        )
                        .width(Length::FillPortion(1))
                )
                    .style(transparent_content_container)
                    .clip(true)
                    .into(),
            ]).into()
        }
        PropertyValue::Size(ref value1, ref value2) => {
            let function = if override_disabled {
                None
            } else {
                property.get_on_modified().map(|function| {
                    Rc::new(move |new_value1: String, new_value2: String| {
                        if is_uint(&new_value1) && is_uint(&new_value2) {
                            return function(
                                PropertyValue::Point(
                                    new_value1.into_boxed_str(),
                                    new_value2.into_boxed_str()
                                )
                            );
                        }
                        Message::None
                    })
                })
            };

            row([
                custom_container(
                    text_input("...", &value1)
                        .on_input_maybe(
                            function.clone().map(|func| {
                                let old_value = value2.clone();

                                move |new_value| func(new_value, old_value.to_string())
                            })
                        )
                        .width(Length::FillPortion(1))
                )
                    .style(transparent_content_container)
                    .clip(true)
                    .into(),
                text(" x ").width(Length::Shrink).into(),
                custom_container(
                    text_input("...", &value2)
                        .on_input_maybe(
                            function.clone().map(|func| {
                                let old_value = value1.clone();

                                move |new_value| func(new_value, old_value.to_string())
                            })
                        )
                        .width(Length::FillPortion(1))
                )
                    .style(transparent_content_container)
                    .clip(true)
                    .into(),
            ]).into()
        }
        PropertyValue::File(ref path, ref constraints) => {
            let constraints_clone = constraints.clone();

            row([
                custom_container(
                    text_input(
                        "Select File",
                        &path
                            .clone()
                            .map(|file| file.to_str().unwrap().to_owned())
                            .unwrap_or_default()
                    ).width(Length::FillPortion(3))
                )
                    .style(transparent_content_container)
                    .width(Length::Fill)
                    .clip(true)
                    .into(),
                default_button(svg(ASSETS.svgs["folder"].clone()))
                    .on_press_with(
                        property
                            .get_on_modified()
                            .map(move |func| {
                                Box::new(move || {
                                    if
                                        !override_disabled &&
                                        let Some(file) = pick_file(constraints_clone.clone())
                                    {
                                        return func(PropertyValue::File(Some(file), vec![]));
                                    }
                                    Message::None
                                }) as Box<dyn Fn() -> Message>
                            })
                            .unwrap_or(Box::new(|| Message::None))
                    )
                    .width(Length::Fixed(globals::PIXEL_SIZE * 32.0))
                    .height(Length::Shrink)
                    .into(),
            ])
                .height(Length::Shrink)
                .into()
        }
        PropertyValue::Image(ref value) => image(value.as_ref()).width(Length::Fill).into(),
        PropertyValue::None => text("No value").into(),
    }
}
