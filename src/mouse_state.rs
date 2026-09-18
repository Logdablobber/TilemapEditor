use iced::Vector;

#[derive(Default)]
pub struct MouseState {
	pub pos: Vector,
	pub left_down: bool,
	pub right_down: bool,
	pub middle_down: bool,
}