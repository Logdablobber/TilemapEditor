
use iced::{Element, Rectangle, Renderer, Size, Theme, Vector, advanced::{Layout, Widget, layout, overlay, widget}, };

use crate::{Message, widgets::reorderable_list::list_item::ReorderableListItem};

pub struct ReorderableList<'a> {
	id: iced::widget::Id,
	items: Vec<Element<'a, Message, Theme, Renderer>>,
	on_reordered: Option<Box<dyn Fn(Vec<usize>) -> Message>>,
	item_height: f32,
}

impl<'a> ReorderableList<'a> {
	pub fn new(items: Vec<Element<'a, Message, Theme, Renderer>>, drag_area_width: f32, item_height: f32) -> ReorderableList<'a> {

		let items_len = items.len();

		let mut draggable_items = Vec::with_capacity(items_len);

		let mut items = items.into_iter();

		let id = iced::widget::Id::unique();

		for i in 0..items_len {
			draggable_items.push(ReorderableListItem {
				content: items.next().unwrap(),
				drag_area_size: drag_area_width,
				original_index: i,
				item_height: item_height,
				item_count: items_len,
				parent_id: id.clone()
			}.into());
		}

		ReorderableList { 
			id: id,
			items: draggable_items, 
			on_reordered: None, 
			item_height: item_height 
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

	fn diff(&self, tree: &mut widget::Tree) {
		tree.diff_children(self.items.iter().map(|item| item.as_widget()).collect::<Vec<_>>().as_slice());
	}

	fn layout(
		&mut self,
		tree: &mut iced::advanced::widget::Tree,
		renderer: &Renderer,
		limits: &iced::advanced::layout::Limits,
	) -> iced::advanced::layout::Node {
		let mut height = 0.0;
		let mut width = 0.0;

		let mut children = Vec::with_capacity(self.items.len());

		for i in 0..self.items.len() {
			let child = &mut self.items[i];

			let child_layout = child.as_widget_mut().layout(&mut tree.children[i], renderer, limits);

			let size = child_layout.size();

			height += size.height;
			
			if size.width > width {
				width = size.width;
			}

			children.push(child_layout);
		}
		
		layout::Node::with_children(Size::new(width, height), children)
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

		for i in 0..self.items.len() {

			let item = &self.items[i];
		
			item.as_widget().draw(&tree.children[i], renderer, theme, style, layout.child(i), cursor, viewport);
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