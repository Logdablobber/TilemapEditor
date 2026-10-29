use std::rc::Rc;

use iced::{
    Length,
    alignment::Horizontal,
    widget::{ Space, checkbox, column, container, image, row, rule, text, text_input },
};

use crate::{
    Message,
    utils::funcs::{ is_float, is_int, is_uint },
    widgets::property_editor::property::{ Property, PropertyGroup, PropertyType },
};

pub fn view(
    property_groups: Option<Vec<PropertyGroup>>
) -> iced::Element<'static, Message, iced::Theme, iced::Renderer> {
    if let Some(properties) = property_groups {
        return column(
            properties
                .into_iter()
                .map(|v| view_group(v))
                .collect::<Vec<_>>()
        ).into();
    }

    Space::new().into()
}

fn view_group(
    group: PropertyGroup
) -> iced::Element<'static, Message, iced::Theme, iced::Renderer> {
    column![
        container(text!("{}", group.name)).align_x(Horizontal::Center).width(Length::Fill),
        rule::horizontal(1.0),
        column(
            group.properties
                .into_iter()
                .map(|property| view_property(property))
                .collect::<Vec<_>>()
        )
    ].into()
}

fn view_property(
    property: Property
) -> iced::Element<'static, Message, iced::Theme, iced::Renderer> {
    column![
        Space::new().height(2.0),
        row![
            container(text!("{}", property.name)).align_left(Length::Fill),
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

            text_input("Enter value...", value.as_str()).on_input_maybe(function).into()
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

            text_input("Enter value...", value.as_str()).on_input_maybe(function).into()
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

            text_input("Enter value...", value.as_str()).on_input_maybe(function).into()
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

            text_input("Enter value...", value.as_str()).on_input_maybe(function).into()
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
                    .width(Length::FillPortion(1)),
                text!(" , ").width(Length::Shrink),
                text_input("...", value2.as_str())
                    .on_input_maybe(
                        function.clone().map(|func| {
                            let old_value = value1.clone();

                            move |new_value| { func(new_value, old_value.clone()) }
                        })
                    )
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
                    .width(Length::FillPortion(1)),
                text!(" x ").width(Length::Shrink),
                text_input("...", value2.as_str())
                    .on_input_maybe(
                        function.clone().map(|func| {
                            let old_value = value1.clone();

                            move |new_value| { func(new_value, old_value.clone()) }
                        })
                    )
                    .width(Length::FillPortion(1))
            ].into()
        }
        PropertyType::Image(ref value) => { image(value.as_ref()).width(Length::Fill).into() }
        PropertyType::None => { text("No value").into() }
    }
}
