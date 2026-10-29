use iced::Vector;

#[derive(Default, Clone)]
pub struct MouseState {
    pub pos: Option<Vector>,
    pub left_down: bool,
    pub right_down: bool,
    pub middle_down: bool,
}
