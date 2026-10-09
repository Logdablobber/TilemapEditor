use iced::{Length, advanced::widget::Text, alignment::Horizontal, widget::{Rule, Space, checkbox, column, container, row, rule, text, text_input}};

use crate::{Message, utils::funcs::{is_float, is_int, is_uint}, widgets::property_editor::property::{self, Property, PropertyGroup, PropertyType}};

pub fn view(property_groups: Option<Vec<PropertyGroup>>) -> iced::Element<'static, Message, iced::Theme, iced::Renderer> {

	if let Some(properties) = property_groups {
		return column(
			properties.into_iter().map(|v| view_group(v)).collect::<Vec<_>>())
		.into()
	}

	Space::new().into()
}

fn view_group(group: PropertyGroup) -> iced::Element<'static, Message, iced::Theme, iced::Renderer> {
	column![
		container(text!("{}", group.name)).align_x(Horizontal::Center).width(Length::Fill),
		rule::horizontal(1.0),
		column(
			group.properties.into_iter().map(|property| view_property(property)).collect::<Vec<_>>()
		)
	].into()
}

fn view_property(property: Property) -> iced::Element<'static, Message, iced::Theme, iced::Renderer> {
	column![
		Space::new().height(2.0),
		row![
			container(text!("{}", property.name)).align_left(Length::Fill),
			container(get_property_input(property)).align_right(Length::Fill)
		],
		Space::new().height(2.0)
	].into()
}

fn get_property_input(mut property: Property) -> iced::Element<'static, Message, iced::Theme, iced::Renderer> {
	match property.value {
		PropertyType::String(ref value) => {
			let function = property.on_modified.take().map(|function| {
				move |new_value: String| {
					function(PropertyType::String(new_value))
				}
			});

			text_input("Enter value...", value.as_str()).on_input_maybe(function).into()
		},
		PropertyType::Bool(ref value) => {
			let function = property.on_modified.take().map(|function| {
				move |new_value: bool| {
					function(PropertyType::Bool(new_value))
				}
			});

			checkbox(*value).on_toggle_maybe(function).into()
		},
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
		},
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
		},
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
		},
		PropertyType::None => {
			text("No value").into()
		},
	}
}