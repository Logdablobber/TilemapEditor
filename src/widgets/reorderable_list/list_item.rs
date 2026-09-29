use std::{rc::Rc, sync::Arc};

use iced::{Element, Length, Rectangle, Renderer, Size, Theme, Vector, advanced::{Layout, Overlay, Renderer as _, Widget, graphics::geometry::{Renderer as _, frame::Backend as _}, layout, overlay, widget::{self, operate}}, widget::Action};

use crate::{Message, widgets::reorderable_list::list_operation};

pub struct ReorderableListItem<'a> {
	pub content: Element<'a, Message, Theme, Renderer>,
	pub drag_area_size: f32,
	pub original_index: usize,
	pub item_height: f32,
	pub item_count: usize,
	pub parent_id: iced::widget::Id
}

impl Widget<Message, Theme, Renderer> for ReorderableListItem<'_> {
	fn size(&self) -> Size<iced::Length> {
		
		let size = self.content.as_widget().size();

		if let Length::Fixed(width) = size.width {
			return Size::new(Length::Fixed(width + self.drag_area_size), Length::Fixed(self.item_height));
		}

		return size;
	}

	fn layout(
		&mut self,
		tree: &mut iced::advanced::widget::Tree,
		renderer: &Renderer,
		limits: &layout::Limits,
	) -> layout::Node {
		let child_layout = self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits);
		let child_bounds = child_layout.bounds();

		let state = tree.state.downcast_ref::<ReorderableListItemState>();

		let pos = iced::Point::new(0.0, self.item_height * state.current_index as f32);

		return layout::Node::with_children(Size::new(child_bounds.size().width + self.drag_area_size, self.item_height), vec![child_layout]).move_to(pos)
	}

	fn tag(&self) -> widget::tree::Tag {
		struct Marker;

		widget::tree::Tag::of::<Marker>()
	}

	fn state(&self) -> iced::advanced::widget::tree::State {
		widget::tree::State::new(ReorderableListItemState {
			current_index: self.original_index,
			id: iced::widget::Id::unique(),
			mouse_offset: Vector::ZERO,
			picked_up: false,
		})
	}

	fn draw(
		&self,
		tree: &iced::advanced::widget::Tree,
		renderer: &mut Renderer,
		theme: &Theme,
		style: &iced::advanced::renderer::Style,
		layout: layout::Layout<'_>,
		cursor: iced::advanced::mouse::Cursor,
		viewport: &iced::Rectangle,
	) {
		let state = tree.state.downcast_ref::<ReorderableListItemState>();

		let bounds = layout.bounds();

		let mut frame = renderer.new_frame(bounds);

		if state.picked_up {
			frame.fill_rectangle(bounds.position(), bounds.size(), theme.palette().background.scale_alpha(0.5));

			renderer.draw_geometry(frame.into_geometry());

			return;
		}

		frame.fill_rectangle(bounds.position(), bounds.size(), theme.palette().background);

		renderer.draw_geometry(frame.into_geometry());

		let translation = Vector::new(self.drag_area_size, 0.0);

		renderer.with_layer(*viewport, |renderer| {
			renderer.with_translation(translation, |renderer| {
				self.content.as_widget().draw(&tree.children[0], renderer, theme, style, layout.children().next().unwrap(), cursor - translation, &(*viewport - translation));
			});
		});
	}

	fn children(&self) -> Vec<widget::Tree> {
		vec![widget::Tree::new(self.content.as_widget())]
	}

	fn diff(&self, tree: &mut widget::Tree) {
		tree.diff_children(std::slice::from_ref(&self.content));
	}

	fn mouse_interaction(
		&self,
		tree: &widget::Tree,
		layout: layout::Layout<'_>,
		cursor: iced::advanced::mouse::Cursor,
		viewport: &iced::Rectangle,
		renderer: &Renderer,
	) -> iced::advanced::mouse::Interaction
	{	
		let bounds = layout.bounds();

		let drag_box = Rectangle::new(bounds.position(), Size::new(self.drag_area_size, bounds.height));

		if cursor.is_over(drag_box) {
			return iced::advanced::mouse::Interaction::Grab;
		}

		if cursor.is_over(bounds) {
			return self.content.as_widget().mouse_interaction(tree, layout, cursor, viewport, renderer);
		}

		return iced::advanced::mouse::Interaction::None;
	}

	fn overlay<'a>(
		&'a mut self,
		tree: &'a mut widget::Tree,
		layout: layout::Layout<'a>,
		renderer: &Renderer,
		viewport: &Rectangle,
		offset: Vector,
	) -> Option<iced::advanced::overlay::Element<'a, Message, Theme, Renderer>>
	{
		let state = tree.state.downcast_mut::<ReorderableListItemState>();

		if !state.picked_up {
			return self.content.as_widget_mut().overlay(&mut tree.children[0], layout.child(0), renderer, &(*viewport - Vector::new(self.drag_area_size, 0.0)), offset);
		}

		Some(overlay::Element::new(Box::new(ListItemOverlay {
			list_item: self,
			state: tree,
			viewport: *viewport,
			layout: layout
		})))
	}

	fn update(
		&mut self,
		tree: &mut widget::Tree,
		event: &iced::Event,
		layout: Layout<'_>,
		cursor: iced::advanced::mouse::Cursor,
		renderer: &Renderer,
		clipboard: &mut dyn iced::advanced::Clipboard,
		shell: &mut iced::advanced::Shell<'_, Message>,
		viewport: &Rectangle,
	)
	{
		let state = tree.state.downcast_mut::<ReorderableListItemState>();
		let bounds = layout.bounds();

		let translation = Vector::new(self.drag_area_size, 0.0);

		let drag_area = Rectangle::new(bounds.position(), Size::new(self.drag_area_size, bounds.height));

		let cursor_pos = cursor.position_in(drag_area);

		if let Some(cursor_pos) = cursor_pos {
			match event {
				iced::Event::Mouse(mouse_event) => {
					match mouse_event {
						iced::mouse::Event::ButtonPressed(button) => {
							match button {
								iced::mouse::Button::Left => {
									state.picked_up = true;
									state.mouse_offset = Vector::new(cursor_pos.x, cursor_pos.y);
									println!("Picked up!");
								},
								_ => {}
							}
						},
						_ => {}
					}
				},
				_ => {}
			}
		}
		else {
			self.content.as_widget_mut().update(&mut tree.children[0], event, layout.children().next().unwrap(), cursor - translation, renderer, clipboard, shell, &(*viewport - translation));
		}
	}

	fn operate(
		&mut self,
		tree: &mut widget::Tree,
		layout: Layout<'_>,
		_renderer: &Renderer,
		operation: &mut dyn widget::Operation,
	)
	{
		let state = tree.state.downcast_mut::<ReorderableListItemState>();

		operation.custom(Some(&self.parent_id), layout.bounds(), state);
	}
}

impl<'a> Into<Element<'a, Message, Theme, Renderer>> for ReorderableListItem<'a> {
	fn into(self) -> Element<'a, Message, Theme, Renderer> {
		Element::new(self)
	}
}

struct ListItemOverlay<'a, 'b> {
	list_item: &'a mut ReorderableListItem<'b>,
	state: &'a mut widget::Tree,
	viewport: Rectangle,
	layout: Layout<'a>,
}

impl ListItemOverlay<'_, '_> {
	fn get_pos(&self, cursor: &iced::advanced::mouse::Cursor) -> Vector {
		let bounds = self.layout.bounds();
		let state = self.state.state.downcast_ref::<ReorderableListItemState>();

		let cursor_pos = cursor.position().unwrap_or_default();

		let y = cursor_pos.y - bounds.y - state.mouse_offset.y;

		// TODO: clamp y
		
		Vector::new(-self.viewport.x, y)
	}
}

impl Overlay<Message, Theme, Renderer> for ListItemOverlay<'_, '_> {
	fn layout(&mut self, _renderer: &Renderer, _bounds: Size) -> layout::Node {
		let bounds = self.layout.bounds();

		layout::Node::new(bounds.size()).move_to(bounds.position())
	}

	fn mouse_interaction(
		&self,
		_layout: Layout<'_>,
		_cursor: iced::advanced::mouse::Cursor,
		_renderer: &Renderer,
	) -> iced::advanced::mouse::Interaction
	{
		return iced::advanced::mouse::Interaction::Grabbing
	}

	fn update(
		&mut self,
		event: &iced::Event,
		_layout: Layout<'_>,
		_cursor: iced::advanced::mouse::Cursor,
		_renderer: &Renderer,
		_clipboard: &mut dyn iced::advanced::Clipboard,
		shell: &mut iced::advanced::Shell<'_, Message>,
	)
	{
		let state = self.state.state.downcast_mut::<ReorderableListItemState>();

		match event {
			iced::Event::Mouse(mouse_event) => {
				match mouse_event {
					iced::mouse::Event::CursorMoved { position } => {

						let bounds = self.layout.bounds();

						let pos = ((position.y - bounds.y + self.viewport.y - state.mouse_offset.y) / (self.list_item.item_height * 2.0)) as i32 + state.current_index as i32;

						if pos >= 0 {
							let pos = pos as usize;

							if pos != state.current_index && pos < self.list_item.item_count {
								let t = operate(list_operation::move_item::<()>(state.id.clone(), state.current_index, pos));

								
							}
						}

						shell.request_redraw();
						shell.capture_event();
					},
					iced::mouse::Event::ButtonReleased( button ) => {
						if matches!(button, iced::mouse::Button::Left) {
							state.picked_up = false;

							shell.request_redraw();

							shell.capture_event();

							println!("Put down!");
						}
					}
					_ => {}
				}
			},
			_ => {}
		}
	}

	fn draw(
		&self,
		renderer: &mut Renderer,
		theme: &Theme,
		style: &iced::advanced::renderer::Style,
		_layout: layout::Layout<'_>,
		cursor: iced::advanced::mouse::Cursor,
	) {
		let bounds = self.layout.bounds();
		
		let translation = self.get_pos(&cursor);

		renderer.with_layer(self.viewport, |renderer| {
			renderer.with_translation(translation, |renderer| {

				let mut frame = renderer.new_frame(bounds);

				frame.fill_rectangle(bounds.position(), bounds.size(), theme.palette().background);

				renderer.draw_geometry(frame.into_geometry());

				let item_translation = Vector::new(self.list_item.drag_area_size, 0.0);

				renderer.with_layer(bounds, |renderer| {
					renderer.with_translation(item_translation, |renderer| {

						self.list_item.content.as_widget().draw(&self.state.children[0], renderer, theme, style, self.layout.children().next().unwrap(), cursor - translation - item_translation, &(self.viewport - item_translation - translation));
					});
				});
			});
		});
	}

	fn overlay<'a>(
		&'a mut self,
		_layout: layout::Layout<'a>,
		renderer: &Renderer,
	) -> Option<overlay::Element<'a, Message, Theme, Renderer>>
	{
		let translation = Vector::new(self.list_item.drag_area_size, 0.0);

		self.list_item.content.as_widget_mut().overlay(
			self.state, 
			self.layout, 
			renderer, 
			&(self.viewport - translation), 
			translation)
	}
}

pub struct ReorderableListItemState {
	current_index: usize,
	picked_up: bool,
	mouse_offset: Vector,
	id: iced::widget::Id,
}

impl ReorderableListItemState {
	pub fn move_item(&mut self, from: usize, to: usize) {
		if from < self.current_index && to < self.current_index || 
			from > self.current_index && to > self.current_index {
		
			return;
		}

		if from == self.current_index {
			self.current_index = from;
			return;
		}

		if from < self.current_index {
			self.current_index -= 1;
			return;
		}

		self.current_index += 1;
	}
}