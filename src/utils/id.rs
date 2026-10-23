use uuid::Uuid;

pub type ID = Uuid;

pub fn unique() -> ID {
	Uuid::new_v4()
}