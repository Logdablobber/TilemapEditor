
use iced::{Element, Length, Point, Rectangle, Renderer, Size, Theme, Vector, advanced::{Layout, Overlay, Renderer as _, Widget, graphics::geometry::{Renderer as _, frame::Backend as _}, layout::{self, Limits}, overlay, widget}, widget::Id, };

use crate::{Message, utils::{funcs::layout_to_node, math::clamp_f32}, widgets::reorderable_list::list_operations::OrderedList};

pub struct ReorderableList<'a> {
	id: Id,
	items: Vec<Element<'a, Message, Theme, Renderer>>,
	on_reordered: Option<Box<dyn Fn(Vec<usize>) -> Message>>,
	item_height: f32,
	drag_area_width: f32,
}

impl<'a> ReorderableList<'a> {
	pub fn new(items: Vec<Element<'a, Message, Theme, Renderer>>, 
				drag_area_width: f32, 
				item_height: f32,
				id: Id) -> ReorderableList<'a> {

		ReorderableList { 
			id: id,
			items: items, 
			on_reordered: None, 
			item_height: item_height,
			drag_area_width: drag_area_width
		}
	}

	pub fn on_reordered(mut self, message: impl Fn(Vec<usize>) -> Message + 'static) -> Self {
		self.on_reordered = Some(Box::new(message));

		self
	}

	fn move_item(&mut self, state: &mut ReorderableListState, from: usize, to: usize) {
		for i in 0..state.order.len() {
			let item = state.order[i];

			if item == from {
				state.order[i] = to;
				continue;
			}

			if (item > from && item > to) ||
				(item < from && item < to) {
				continue;
			}

			if item > from && item <= to {
				state.order[i] -= 1;
				continue;
			}

			state.order[i] += 1;
		}
	}
}

impl Widget<Message, Theme, Renderer> for ReorderableList<'_> {
	fn size(&self) -> iced::Size<iced::Length> {
		
		return iced::Size::new(iced::Length::Fill, iced::Length::Fill);
	}

	fn children(&self) -> Vec<widget::Tree> {
		self.items.iter().map(|item| widget::Tree::new(item.as_widget())).collect()
	}

	fn state(&self) -> widget::tree::State {
		let mut order = Vec::with_capacity(self.items.len());

		for i in 0..self.items.len() {
			order.push(i);
		}

		widget::tree::State::new(ReorderableListState {
			order: order,
			..Default::default()
		})
	}

	fn tag(&self) -> widget::tree::Tag {
		struct Marker;

		widget::tree::Tag::of::<Marker>()
	}

	fn diff(&self, tree: &mut widget::Tree) {
		tree.diff_children(self.items.iter().map(|item| item.as_widget()).collect::<Vec<_>>().as_slice());
	}

	fn layout(
		&mut self,
		tree: &mut iced::advanced::widget::Tree,
		renderer: &Renderer,
		limits: &iced::advanced::layout::Limits,
	) -> iced::advanced::layout::Node {

		let mut width = 0.0; 
		let item_count = self.items.len();

		let mut children = Vec::with_capacity(item_count);

		let limits = Limits::new(Size::new(limits.min().width, self.item_height), Size::new(limits.max().width, self.item_height));

		for i in 0..item_count {
			let child = &mut self.items[i];

			let child_layout = child.as_widget_mut().layout(&mut tree.children[i], renderer, &limits);

			let size = child_layout.size();
			
			if size.width > width {
				width = size.width;
			}

			children.push(child_layout);
		}
		
		layout::Node::with_children(Size::new(width + self.drag_area_width, self.item_height * item_count as f32), children)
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
		let state = tree.state.downcast_ref::<ReorderableListState>();

		let bounds = layout.bounds();

		for i in 0..self.items.len() {

			let y = state.order[i] as f32 * self.item_height;

			renderer.with_layer(*viewport, |renderer| {
				let offset = Vector::new(0.0, y);

				renderer.with_translation(offset, |renderer| {

					let child_layout = layout.child(i);
					let child_bounds = child_layout.bounds();

					let mut frame = renderer.new_frame(bounds);

					if state.grabbed_index.is_some_and(|value| value == i) {

						frame.fill_rectangle(child_bounds.position(), Size::new(bounds.width, child_bounds.height), theme.palette().background.scale_alpha(0.5));

						renderer.draw_geometry(frame.into_geometry());
						return;
					}

					frame.fill_rectangle(child_bounds.position(), Size::new(bounds.width, child_bounds.height), theme.palette().background);

					renderer.draw_geometry(frame.into_geometry());

					let x_offset = Vector::new(self.drag_area_width, 0.0);

					let item = &self.items[i];
				
					renderer.with_layer(child_bounds + x_offset, |renderer| {
						renderer.with_translation(x_offset, |renderer| {
							item.as_widget().draw(&tree.children[i], renderer, theme, style, child_layout, cursor - x_offset - offset, &(*viewport - x_offset - offset));
						});
					});
				});
			});
		}
	}

	fn update(
		&mut self,
		tree: &mut iced::advanced::widget::Tree,
		event: &iced::Event,
		layout: layout::Layout<'_>,
		cursor: iced::advanced::mouse::Cursor,
		renderer: &Renderer,
		clipboard: &mut dyn iced::advanced::Clipboard,
		shell: &mut iced::advanced::Shell<'_, Message>,
		viewport: &iced::Rectangle,
	)
	{
		let bounds = layout.bounds();
		let state = tree.state.downcast_mut::<ReorderableListState>();

		let cursor_pos = cursor.position_in(bounds);

		if let Some(cursor_pos) = cursor_pos {

			match event {
				iced::event::Event::Mouse(mouse_event) => {
					match mouse_event {
						iced::mouse::Event::ButtonPressed(button) => {
							if *button == iced::mouse::Button::Left && 
								cursor_pos.x < self.drag_area_width &&
								cursor_pos.x >= 0.0 &&
								cursor_pos.y < self.items.len() as f32 * self.item_height &&
								cursor_pos.y >= 0.0 &&
								state.grabbed_index.is_none() {
								
								let index = (cursor_pos.y / self.item_height) as usize;

								state.grabbed_index = state.order.iter().position(|item| *item == index);
								state.mouse_offset = Vector::new(cursor_pos.x, cursor_pos.y - index as f32 * self.item_height);
							}
						},
						_ => {}					
					}
				},
				_ => {}
			}
		}


		for i in 0..self.items.len() {
			self.items[i].as_widget_mut().update(&mut tree.children[i], event, layout.child(i), cursor, renderer, clipboard, shell, viewport);
		}
	}

	fn overlay<'a>(
		&'a mut self,
		tree: &'a mut widget::Tree,
		layout: Layout<'a>,
		_renderer: &Renderer,
		viewport: &Rectangle,
		translation: Vector,
	) -> Option<overlay::Element<'a, Message, Theme, Renderer>>
	{
		let state = tree.state.downcast_mut::<ReorderableListState>();

		if state.grabbed_index.is_some() {

			return Some(overlay::Element::new(Box::new(ReorderableListOverlay {
				list: self,
				state: tree,
				layout: layout,
				viewport: *viewport,
				translation: translation + Vector::new(0.0, viewport.y)
			})))
		}

		None
	}

	fn operate(
		&mut self,
		tree: &mut widget::Tree,
		layout: Layout<'_>,
		renderer: &Renderer,
		operation: &mut dyn widget::Operation,
	)
	{
		let state = tree.state.downcast_mut::<ReorderableListState>();
		operation.custom(Some(&self.id), layout.bounds(), state);

		for item in self.items
				.iter_mut()
				.zip(tree.children.iter_mut())
				.zip(layout.children()) {
			item.0.0.as_widget_mut().operate(item.0.1, item.1, renderer, operation);
		}
	}
}

impl<'a> From<ReorderableList<'a>> for Element<'a, Message, Theme, Renderer> {
	fn from(value: ReorderableList<'a>) -> Self {
		Element::new(value)
	}
}

struct ReorderableListOverlay<'a, 'b> {
	list: &'a mut ReorderableList<'b>,
	state: &'a mut iced::advanced::widget::Tree,
	layout: Layout<'a>,
	viewport: Rectangle,
	translation: Vector,
}

impl Overlay<Message, Theme, Renderer> for ReorderableListOverlay<'_, '_> {
	fn layout(&mut self, _renderer: &Renderer, _bounds: Size) -> layout::Node {
		layout::Node::new(Size::new(self.layout.bounds().width, self.list.item_height))
	}

	fn draw(
		&self,
		renderer: &mut Renderer,
		theme: &Theme,
		style: &iced::advanced::renderer::Style,
		_layout: Layout<'_>,
		cursor: iced::advanced::mouse::Cursor,
	) {
		let state = self.state.state.downcast_ref::<ReorderableListState>();

		// grabbed index cannot be null if this overlay exists
		let index = state.grabbed_index.unwrap();
		let item = &self.list.items[index];

		let bounds = Rectangle::new(Point::new(self.layout.position().x, 0.0), Size::new(self.layout.bounds().width, self.list.item_height));

		if let Some(cursor_pos) = cursor.position() {

			let y = clamp_f32(-self.viewport.y, self.list.item_height * self.list.items.len() as f32 - self.viewport.y, cursor_pos.y - state.mouse_offset.y + self.translation.y + bounds.y);
			
			let translation = Point::new(self.translation.x + bounds.x, y);
			let translation = Vector::new(translation.x, translation.y);

			renderer.with_layer(self.viewport, |renderer| {
				renderer.with_translation(translation, |renderer| {
				
					let mut frame = renderer.new_frame(Rectangle::new(Point::ORIGIN, bounds.size()));

					frame.fill_rectangle(Point::ORIGIN, bounds.size(), theme.palette().background);

					renderer.draw_geometry(frame.into_geometry());

					let child_layout = self.layout.child(index);

					let child_bounds = child_layout.bounds();

					let child_offset = Vector::new(self.list.drag_area_width - child_bounds.x, -child_bounds.y);

					renderer.with_layer(child_bounds + child_offset, |renderer| {
						renderer.with_translation(child_offset, |renderer| {
							item.as_widget().draw(&self.state.children[index], 
												renderer, 
												theme, 
												style, 
												child_layout, 
												cursor - translation - child_offset, 
												&(self.viewport - translation - child_offset));
						});
					});

				});
			});
		}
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
		match event {
			iced::event::Event::Mouse(mouse_event) => {
				match mouse_event {
					iced::mouse::Event::ButtonReleased(button) => {
						match button {
							iced::mouse::Button::Left => {
								let state = self.state.state.downcast_mut::<ReorderableListState>();

								state.grabbed_index = None;
								shell.request_redraw();
							},
							_ => {}
						}
					},
					iced::mouse::Event::CursorMoved { position } => {
						let state = self.state.state.downcast_mut::<ReorderableListState>();

						if let Some(grabbed_index) = state.grabbed_index {
							let mouse_y = position.y - state.mouse_offset.y + self.translation.y + self.viewport.y - self.layout.position().y;

							let index = clamp_f32(0.0, (self.list.items.len() - 1) as f32, mouse_y / self.list.item_height) as usize;

							let order = state.order[grabbed_index];

							if index != order {
								self.list.move_item(state, order, index);
							}

							shell.request_redraw();
						}
					},
					_ => {}
				}
			},
			_ => {}
		}
	}
}

#[derive(Default)]
pub struct ReorderableListState {
	order: Vec<usize>,
	grabbed_index: Option<usize>,
	mouse_offset: Vector,
}

impl OrderedList for ReorderableListState {
	fn get_order(&self) -> Vec<usize> {
		self.order.clone()
	}
}