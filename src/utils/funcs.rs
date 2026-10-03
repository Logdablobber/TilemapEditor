use iced::{Length, Point, Vector, advanced::{Layout, layout::{self, Limits, Node}}};

pub fn layout_to_node(layout: Layout, limits: Limits, zero_child: bool) -> Node {

	let bounds = layout.bounds();

	let child_count = layout.children().len();

	if child_count == 0 {
		return layout::atomic(&limits, Length::Fixed(bounds.width), Length::Fixed(bounds.height)).move_to(bounds.position());
	}

	let mut children = Vec::with_capacity(child_count);

	for child in layout.children() {
		let mut node = layout_to_node(child, limits, false);

		if zero_child {
			node.move_to_mut(Point::ORIGIN);
		}

		children.push(node);
	}

	return Node::with_children(bounds.size().max(limits.min()).min(limits.max()), children).move_to(bounds.position())
}

pub fn v2p(vector: Vector) -> Point {
	Point::new(vector.x, vector.y)
}