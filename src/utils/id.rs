static mut CURRENT_ID: usize = 0;

pub fn get_next_id() -> usize {
	unsafe {
		let id = CURRENT_ID;
		CURRENT_ID += 1;
		return id;
	}
}