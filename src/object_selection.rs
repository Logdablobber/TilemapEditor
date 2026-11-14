use crate::utils::id::ID;

#[derive(Clone, Debug, Default)]
pub struct ObjectSelection {
	pub selected_template: Option<ID>
}