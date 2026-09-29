
use iced::{Element, Point, Rectangle, Renderer, Size, Theme, Vector, advanced::{Layout, Renderer as _, Widget, graphics::geometry::{Renderer as _, frame::Backend as _}, layout, overlay, widget}, };

use crate::{Message, widgets::reorderable_list::list_item::ReorderableListItem};

pub struct ReorderableList<'a> {
	items: Vec<Element<'a, Message, Theme, Renderer>>,
	on_reordered: Option<Box<dyn Fn(Vec<usize>) -> Message>>,
	item_height: f32,
	drag_area_width: f32,
}

impl<'a> ReorderableList<'a> {
	pub fn new(items: Vec<Element<'a, Message, Theme, Renderer>>, drag_area_width: f32, item_height: f32) -> ReorderableList<'a> {

		ReorderableList { 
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

	pub fn move_item(&mut self, from: usize, to: usize) {
		println!("Moving item from {} to {}", from, to);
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

		let limits = &limits.max_height(self.item_height);

		for i in 0..item_count {
			let child = &mut self.items[i];

			let child_layout = child.as_widget_mut().layout(&mut tree.children[i], renderer, limits);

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

		for i in 0..self.items.len() {

			let y = state.order[i] as f32 * self.item_height;

			renderer.with_layer(*viewport, |renderer| {
				let offset = Vector::new(0.0, y);

				renderer.with_translation(offset, |renderer| {

					let child_layout = layout.child(i);
					let child_bounds = child_layout.bounds();

					let mut frame = renderer.new_frame(child_bounds);

					if state.grabbed_index.is_some_and(|value| value == i) {

						frame.fill_rectangle(child_bounds.position(), child_bounds.size() + Size::new(self.drag_area_width, 0.0), theme.palette().background.scale_alpha(0.5));

						renderer.draw_geometry(frame.into_geometry());
						return;
					}

					frame.fill_rectangle(child_bounds.position(), child_bounds.size() + Size::new(self.drag_area_width, 0.0), theme.palette().background);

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
		for i in 0..self.items.len() {
			self.items[i].as_widget_mut().update(&mut tree.children[i], event, layout.child(i), cursor, renderer, clipboard, shell, viewport);
		}
	}

	fn overlay<'a>(
		&'a mut self,
		tree: &'a mut widget::Tree,
		layout: Layout<'a>,
		renderer: &Renderer,
		viewport: &Rectangle,
		translation: Vector,
	) -> Option<overlay::Element<'a, Message, Theme, Renderer>>
	{
		overlay::from_children(self.items.as_mut_slice(), tree, layout, renderer, viewport, translation)
	}

	fn operate(
		&mut self,
		tree: &mut widget::Tree,
		layout: Layout<'_>,
		renderer: &Renderer,
		operation: &mut dyn widget::Operation,
	)
	{
		let mut child_iter = tree.children.iter_mut();
		let mut layout_iter = layout.children();

		for item in &mut self.items {
			item.as_widget_mut().operate(&mut child_iter.next().unwrap(), layout_iter.next().unwrap(), renderer, operation);
		}
	}
}

impl<'a> From<ReorderableList<'a>> for Element<'a, Message, Theme, Renderer> {
	fn from(value: ReorderableList<'a>) -> Self {
		Element::new(value)
	}
}

#[derive(Default)]
struct ReorderableListState {
	order: Vec<usize>,
	grabbed_index: Option<usize>,
	mouse_offset: Vector,
}