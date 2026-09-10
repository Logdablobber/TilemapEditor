use std::ops::{Add, AddAssign, Sub, SubAssign};

#[derive(Hash, Eq, Clone, PartialEq)]
pub struct Point {
	pub x: i32,
	pub y: i32
}

impl Point {
	pub fn new(x: i32, y: i32) -> Self {
		Self {
			x,
			y
		}
	}

	pub fn above(&self) -> Self {
		Self {
			x: self.x,
			y: self.y - 1
		}
	}

	pub fn below(&self) -> Self {
		Self {
			x: self.x,
			y: self.y + 1
		}
	}

	pub fn left(&self) -> Self {
		Self {
			x: self.x - 1,
			y: self.y
		}
	}

	pub fn right(&self) -> Self {
		Self {
			x: self.x + 1,
			y: self.y
		}
	}
}

impl Add for Point {
	type Output = Point;

	fn add(self, other: Point) -> Point {
		Point {
			x: self.x + other.x,
			y: self.y + other.y,
		}
	}
}

impl AddAssign for Point {

	fn add_assign(&mut self, rhs: Self) {
		self.x += rhs.x;
		self.y += rhs.y;
	} 
}

impl Sub for Point {
	type Output = Point;

	fn sub(self, other: Point) -> Point {
		Point {
			x: self.x - other.x,
			y: self.y - other.y,
		}
	}
}

impl SubAssign for Point {
	fn sub_assign(&mut self, rhs: Self) {
		self.x -= rhs.x;
		self.y -= rhs.y;
	}
}