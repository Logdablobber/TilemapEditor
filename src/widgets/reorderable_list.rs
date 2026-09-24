use iced::{Element, Length, Rectangle, Renderer, Size, Theme, Vector, advanced::{Renderer as _, Widget, graphics::geometry::{Renderer as _, frame::Backend as _}, layout, widget}};

use crate::Message;

struct ReorderableListItem<'a> {
	content: Element<'a, Message, Theme, Renderer>,
	drag_area_size: f32,
	original_index: usize,
}

impl Widget<Message, Theme, Renderer> for ReorderableListItem<'_> {
	fn size(&self) -> Size<iced::Length> {
		
		let size = self.content.as_widget().size();

		if let Length::Fixed(width) = size.width {
			return Size::new(Length::Fixed(width + self.drag_area_size), size.height);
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

		return layout::Node::new(child_layout.size() + Size::new(self.drag_area_size, 0.0)).move_to(child_layout.bounds().position())
	}

	fn tag(&self) -> widget::tree::Tag {
		struct Marker;

		widget::tree::Tag::of::<Marker>()
	}

	fn state(&self) -> iced::advanced::widget::tree::State {
		widget::tree::State::new(ReorderableListItemState {
			original_index: self.original_index,
			current_index: self.original_index,
			..Default::default()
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
		let bounds = layout.bounds();

		let mut frame = renderer.new_frame(bounds);

		frame.fill_rectangle(bounds.position(), bounds.size(), theme.palette().background);

		renderer.draw_geometry(frame.into_geometry());

		let translation = Vector::new(self.drag_area_size, 0.0);

		renderer.with_layer(*viewport, |renderer| {
			renderer.with_translation(translation, |renderer| {
				self.content.as_widget().draw(&tree.children[0], renderer, theme, style, layout.children().next().unwrap(), cursor + translation, &(*viewport + translation));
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
		let drag_box = Rectangle::new(viewport.position(), Size::new(self.drag_area_size, viewport.height));

		if cursor.is_over(drag_box) {
			return iced::advanced::mouse::Interaction::Grab;
		}

		if cursor.is_over(*viewport) {
			return self.content.as_widget().mouse_interaction(tree, layout, cursor, viewport, renderer);
		}

		return iced::advanced::mouse::Interaction::None;
	}
}


pub struct ReorderableList<'a> {
	items: Vec<ReorderableListItem<'a>>,
	on_reordered: Option<Box<dyn Fn(Vec<usize>) -> Message>>
}

impl<'a> ReorderableList<'a> {
	pub fn new(items: Vec<Element<'a, Message, Theme, Renderer>>, drag_area_width: f32) -> ReorderableList<'a> {

		let items_len = items.len();

		let mut draggable_items = Vec::with_capacity(items_len);

		let mut items = items.into_iter();

		for i in 0..items_len {
			draggable_items.push(ReorderableListItem {
				content: items.next().unwrap(),
				drag_area_size: drag_area_width,
				original_index: i
			});
		}

		ReorderableList { items: draggable_items, on_reordered: None }
	}

	pub fn on_reordered(mut self, message: impl Fn(Vec<usize>) -> Message + 'static) -> Self {
		self.on_reordered = Some(Box::new(message));

		self
	}
}

impl Widget<Message, Theme, Renderer> for ReorderableList<'_> {
	fn size(&self) -> iced::Size<iced::Length> {
		
		return iced::Size::new(iced::Length::Fill, iced::Length::Fill);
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

		for child in &mut self.items {
			let child_layout = child.content.as_widget_mut().layout(tree, renderer, limits);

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
		
	}

	fn update(
		&mut self,
		_tree: &mut iced::advanced::widget::Tree,
		_event: &iced::Event,
		_layout: layout::Layout<'_>,
		_cursor: iced::advanced::mouse::Cursor,
		_renderer: &Renderer,
		_clipboard: &mut dyn iced::advanced::Clipboard,
		_shell: &mut iced::advanced::Shell<'_, Message>,
		_viewport: &iced::Rectangle,
	)
	{
		
	}
}

pub struct ReorderableListState {

}


#[derive(Default)]
struct ReorderableListItemState {
	original_index: usize,
	current_index: usize,
	picked_up: bool
}