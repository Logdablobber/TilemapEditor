use std::{cell::RefCell, rc::Rc};

use iced::{Background, Element, Length, Rectangle, Renderer, Theme, Vector, mouse, widget::{Space, container, float, mouse_area}};

use crate::{Message, tilemap::tilemap::TilemapWorld, updating::input::InputEvent::{self, MoveEvent}, widgets::dialogs::tileset_dialog};

#[derive(Default)]
pub enum DialogState {
	#[default]
	None,
	TilesetDialog(Rc<RefCell<TilemapWorld>>),
}

pub fn view<'a>(state: &DialogState) -> Element<'a, Message, Theme, Renderer> {

	if matches!(state, DialogState::None) {
		return Space::new().into()
	}
				
	const LIGHT_GRAY: Background = Background::Color(iced::Color {r:0.0, g:0.0, b:0.0, a:0.5});

	mouse_area(container(
	
		float(container(get_dialog(state)).style(|theme: &Theme| {
			container::rounded_box(theme)
		}).width(Length::Shrink).height(Length::Shrink)
		).translate(center)

	).width(Length::Fill).height(Length::Fill).style(|_| {
	
		container::background(LIGHT_GRAY)
	}))
	.on_press(Message::Input(InputEvent::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Left))))
	.on_release(Message::Input(InputEvent::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Left))))
	.on_right_press(Message::Input(InputEvent::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Right))))
	.on_right_release(Message::Input(InputEvent::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Right))))
	.on_middle_press(Message::Input(InputEvent::MouseEvent(mouse::Event::ButtonPressed(mouse::Button::Middle))))
	.on_middle_release(Message::Input(InputEvent::MouseEvent(mouse::Event::ButtonReleased(mouse::Button::Middle))))
	.on_scroll(|delta| Message::Input(InputEvent::ScrollEvent(delta)))
	.on_move(|pos| Message::Input(MoveEvent(pos))).into()
}

fn center(bounds: Rectangle, viewport: Rectangle) -> Vector {

	let x = (viewport.width - bounds.width) * 0.5;
	let y = (viewport.height - bounds.height) * 0.5;

	return Vector { x, y }
}

fn get_dialog<'a>(state: &DialogState) -> Element<'a, Message> {
	match state {
		DialogState::TilesetDialog(world) => {
		
			tileset_dialog::view(world.clone())
		},
		_ => Space::new().into()
	}
}