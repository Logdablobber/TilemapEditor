use extfn::extfn;
use iced::{Point, Vector};
use num_traits::{Num, pow};

#[extfn]
pub fn distance_squared<T>(self: &Point<T>, other: &Point<T>) -> T 
	where T: Num + Copy {
	
	return pow(self.x - other.x, 2) + pow(self.y - other.y, 2);
}

#[extfn]
pub fn as_vector<T>(self: &Point<T>) -> Vector<T> 
	where T: Num + Copy {
	
	Vector::new(self.x, self.y)	
}