

pub mod point {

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
}

pub mod size {
    use extfn::extfn;
	use iced::Size;

	#[extfn]
	pub fn convert<T1, T2>(self: &Size<T1>) -> Size<T2>
		where T2: From<T1> + Copy,
				T1: Copy {
		
		Size::new(self.width.into(), self.height.into())
	}
}