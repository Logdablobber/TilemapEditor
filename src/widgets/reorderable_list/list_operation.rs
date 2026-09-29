use iced::{advanced::widget::Operation, widget::Id};

use crate::widgets::reorderable_list::list_item::ReorderableListItemState;

pub fn move_item<T>(target: Id, from: usize, to: usize) -> impl Operation<T> + Send {
	struct MoveItem {
		target: Id,
		from: usize,
		to: usize,
	}

	impl<T> Operation<T> for MoveItem {
		fn custom(
			&mut self,
			id: Option<&Id>,
			_bounds: iced::Rectangle,
			state: &mut dyn std::any::Any,
		)
		{
			if let Some(id) = id && *id == self.target {
				let list = state.downcast_mut::<ReorderableListItemState>();

				if let Some(list) = list {
					list.move_item(self.from, self.to);
				}
			}
		}

		fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
			operate(self);
		}
	}

	MoveItem {
		target: target,
		from: from,
		to: to
	}
}