use std::process::Child;

use iced::{Element, Point, Rectangle, Renderer, Size, Theme, Vector, advanced::{Layout, Widget, layout::{self, Node}}};

use crate::{Message, mouse_state::MouseState, utils::{globals, math::clamp_f32}};

pub struct NavArea {
	zoom: f32,
	offset: Vector,
	min_offset: Option<Vector>,
	max_offset: Option<Vector>,
	mouse: MouseState,
	left_drag_enabled: bool, // even if this is false, middle click will still be able to drag
	child: Box<dyn Widget<Message, Theme, Renderer>>
}

impl<'a> NavArea {
	pub fn new(child: Box<dyn Widget<Message, Theme, Renderer>>) -> Self {
		Self {
			zoom: 1.0,
			offset: Vector::ZERO,
			min_offset: None,
			max_offset: None,
			mouse: Default::default(),
			left_drag_enabled: false,
			child: child
		}
	}

	pub fn min_offset(&mut self, offset: Vector) -> &mut Self {
		self.min_offset = Some(offset);

		self
	}

	pub fn max_offset(&mut self, offset: Vector) -> &mut Self {
		self.max_offset = Some(offset);

		self
	}

	pub fn zoom(&mut self, zoom: f32) -> &mut Self {
		self.zoom = zoom;

		self
	}

	fn clamp_offset(&mut self) {
		if let Some(min_offset) = self.min_offset {
			if self.offset.x < min_offset.x {
				self.offset.x = min_offset.x;
			}

			if self.offset.y < min_offset.y {
				self.offset.y = min_offset.y;
			}
		}

		if let Some(max_offset) = self.max_offset {
			if self.offset.x > max_offset.x {
				self.offset.x = max_offset.x;
			}

			if self.offset.y > max_offset.y {
				self.offset.y = max_offset.y;
			}
		}
	}
}

pub fn nav_area<'a>(child: Box<dyn Widget<Message, Theme, Renderer>>) -> NavArea {
	NavArea::new(child)
}

impl<'a, Message> Widget<Message, Theme, Renderer> for NavArea
{
	fn size(&self) -> iced::Size<iced::Length> {
		return iced::Size::new(iced::Length::Fill, iced::Length::Fill)
	}

	fn layout(
		&mut self,
		tree: &mut iced::advanced::widget::Tree,
		renderer: &Renderer,
		limits: &iced::advanced::layout::Limits,
	) -> iced::advanced::layout::Node {
        let mut child_node = self.child.as_mut().layout(&mut tree.children[0], renderer, limits);

		let size = child_node.size() * self.zoom;

        child_node = child_node.align(iced::Alignment::Start, iced::Alignment::Start, size).move_to(Point::new(self.offset.x, self.offset.y));

        layout::Node::with_children(size, vec![child_node])
	}

	fn draw(
		&self,
		tree: &iced::advanced::widget::Tree,
		renderer: &mut Renderer,
		theme: &Theme,
		style: &iced::advanced::renderer::Style,
		layout: iced::advanced::Layout<'_>,
		cursor: iced::advanced::mouse::Cursor,
		viewport: &iced::Rectangle,
	) {
		let bounds = layout.children().next().unwrap().bounds();

		let size = Size::new(bounds.width * self.zoom, bounds.height * self.zoom);

		let node = Node::new(size).translate(self.offset);

		let layout = layout::Layout::new(&node);

		// NOTE: the problem here is that the canvas scales irregardless of scale
		self.child.draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
	}

	fn update(
		&mut self,
		_tree: &mut iced::advanced::widget::Tree,
		event: &iced::Event,
		_layout: layout::Layout<'_>,
		_cursor: iced::advanced::mouse::Cursor,
		_renderer: &Renderer,
		_clipboard: &mut dyn iced::advanced::Clipboard,
		_shell: &mut iced::advanced::Shell<'_, Message>,
		_viewport: &iced::Rectangle,
	)
	{
		match event {
			iced::Event::Mouse(mouse_event) => {
				match mouse_event {
					iced::mouse::Event::ButtonPressed(button) => {
						match button {
							iced::mouse::Button::Left => {
								self.mouse.left_down = true
							},
							iced::mouse::Button::Right => {
								self.mouse.right_down = true
							},
							iced::mouse::Button::Middle => {
								self.mouse.middle_down = true
							},
							_ => {}
						}
					},
					iced::mouse::Event::ButtonReleased(button) => {
						match button {
							iced::mouse::Button::Left => {
								self.mouse.left_down = false
							},
							iced::mouse::Button::Right => {
								self.mouse.right_down = false
							},
							iced::mouse::Button::Middle => {
								self.mouse.middle_down = false
							},
							_ => {}
						}
					}
					iced::mouse::Event::WheelScrolled { delta } => {
						if let iced::mouse::ScrollDelta::Lines { x: _, y } = delta{
							if *y == 0.0 {
								return;
							}

							let old_scale = self.zoom;

							let scale_delta = 1.0 / (1.0 + y * -globals::SCROLL_SPEED);
							self.zoom = clamp_f32(globals::MIN_ZOOM, globals::MAX_ZOOM, scale_delta * self.zoom);

							let zoom_scale_inverse = 1.0 / self.zoom;

							let offset_scale = (old_scale - self.zoom) * zoom_scale_inverse;
							self.offset += self.mouse.pos * offset_scale;
							self.clamp_offset();

							// Note: this may cause unintended behavior when world_offset gets clamped
							self.mouse.pos *= old_scale * zoom_scale_inverse;
							println!("Zooooooooooooooooooooooooooom");
						}
					},
					iced::mouse::Event::CursorMoved { position } => {
						let new_pos = Vector::new(position.x / self.zoom, position.y / self.zoom);

						if (self.left_drag_enabled && self.mouse.left_down) || self.mouse.middle_down {
							let delta = new_pos - self.mouse.pos;

							self.offset += delta;
							self.clamp_offset();
							println!("You're a drag! {} {}", self.offset.x, self.offset.y);
						}

						self.mouse.pos = new_pos;
					}
					_ => {}
				}
			},
			_ => {}
		}
	}
	
	fn children(&self) -> Vec<iced::advanced::widget::Tree> {
		vec![iced::advanced::widget::Tree::new(self.child.as_ref())]
	}

	fn diff(&self, tree: &mut iced::advanced::widget::Tree) {
		tree.diff_children(std::slice::from_ref(&self.child))
	}
}

impl<'a> From<NavArea> for Element<'a, Message, Theme, Renderer> {
	fn from(value: NavArea) -> Self {
		Element::new(value)
	}
}