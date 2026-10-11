use std::sync::LazyLock;

use extfn::extfn;
use iced::{Length, Point, Size, Vector, advanced::{Layout, layout::{self, Limits, Node}}};
use regex::Regex;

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

#[extfn]
pub fn find_pop<T, P: FnMut(&T) -> bool>(mut self: &mut Vec<T>, predicate: P) -> Option<T> {
	let position = self.iter().position(predicate);

	if let Some(position) = position {
		return Some(self.remove(position));
	}
	
	None
}

#[extfn]
pub fn reorder<T>(mut self: &mut Vec<T>, order: Vec<usize>) -> Vec<usize>
	where T: Default + Clone {
	if self.len() != order.len() {
		panic!("Array and order array had differing lengths");
	}

	let mut old_order = vec![0; self.len()];
	let mut new_items = vec![T::default(); self.len()];

	for i in 0..self.len() {
		let new_index = order[i];

		old_order[new_index] = i;
		new_items[new_index] = self[i].clone();
	}

	*self = new_items;

	old_order
}

#[extfn]
pub fn as_point<T>(self: &Vector<T>) -> Point<T>
	where T: num_traits::Num + Copy {
	return Point::new(self.x, self.y);
}

pub fn is_uint(value: &str) -> bool {
	UINT_REGEX.is_match(value)
}

pub fn is_int(value: &str) -> bool {
	INT_REGEX.is_match(value)
}

pub fn is_float(value: &str) -> bool {
	FLOAT_REGEX.is_match(value)
}

static UINT_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[0-9]*$").unwrap());
static FLOAT_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new("^-?[0-9]*\\.?[0-9]*$").unwrap());
static INT_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new("^-?[0-9]*$").unwrap());