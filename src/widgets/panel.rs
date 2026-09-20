use iced::{Element, Length, Padding, Rectangle, Vector, mouse, widget::{Space, column, container, float, mouse_area}};

use crate::Message;

pub fn panel<'a> (child: Element<'a, Message, iced::theme::Theme, iced::Renderer>,
											padding: Padding,
											width: f32,
											vertical_padding: f32,
											offset: Vector) -> Element<'a, Message, iced::theme::Theme, iced::Renderer>  {
	
	let translation_fn = Box::new(move |_: Rectangle, _: Rectangle| offset);

	float(
		column![
			Space::new().height(vertical_padding),

			mouse_area(container(child).width(Length::Fixed(width)).height(Length::Fill).style(container::rounded_box).padding(padding))
				.on_scroll(Message::ScrollEvent)
				.on_press(Message::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Left)))
				.on_release(Message::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Left)))
				.on_middle_press(Message::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Middle)))
				.on_middle_release(Message::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Middle)))
				.on_right_press(Message::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Right)))
				.on_right_release(Message::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Right)))
				.on_move(Message::MoveEvent), 
				// these are mainly to consume the events 
				// so other widgets don't recieve them

			Space::new().height(vertical_padding)
		]

	).translate(translation_fn).into()
}