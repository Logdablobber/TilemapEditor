static mut CURRENT_ID: u32 = 0;

pub fn bump_id() -> u32 {
	unsafe {
		if CURRENT_ID == u32::MAX {
			panic!("Ran out of IDs...");
		}

		let id = CURRENT_ID;
		CURRENT_ID += 1;
		return id;
	}
}