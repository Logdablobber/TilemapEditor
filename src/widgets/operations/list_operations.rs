use iced::{ advanced::widget::{ Operation, operation::Outcome }, widget::Id };

use crate::widgets::primatives::reorderable_list::ReorderableListState;

pub fn get_list_order(target: Id) -> impl Operation<Vec<usize>> + Send {
    struct GetListOrder {
        target: Id,
        order: Option<Vec<usize>>,
    }

    impl Operation<Vec<usize>> for GetListOrder {
        fn custom(
            &mut self,
            id: Option<&Id>,
            _bounds: iced::Rectangle,
            state: &mut dyn std::any::Any
        ) {
            if let Some(id) = id && *id == self.target {
                if let Some(list) = state.downcast_mut::<ReorderableListState>() {
                    self.order = Some(list.get_order());
                }
            }
        }

        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Vec<usize>>)) {
            operate(self);
        }

        fn finish(&self) -> Outcome<Vec<usize>> {
            if let Some(order) = &self.order {
                return Outcome::Some(order.clone());
            }

            Outcome::None
        }
    }

    GetListOrder {
        target: target,
        order: None,
    }
}

pub fn add_list_item(target: Id) -> impl Operation<()> + Send {
    struct AddListItem {
        target: Id,
    }

    impl Operation<()> for AddListItem {
        fn custom(
            &mut self,
            id: Option<&Id>,
            _bounds: iced::Rectangle,
            state: &mut dyn std::any::Any
        ) {
            if let Some(id) = id && *id == self.target {
                if let Some(list) = state.downcast_mut::<ReorderableListState>() {
                    list.add_item();
                }
            }
        }

        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<()>)) {
            operate(self)
        }
    }

    AddListItem {
        target: target,
    }
}
