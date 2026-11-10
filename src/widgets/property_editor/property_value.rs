use std::{fmt::{ Debug, Display }, str::FromStr};

use iced::{Point, Size};
use serde::{ Deserialize, Serialize };

pub trait PropertyGetTrait {
    fn get_str(&mut self) -> String;
}

pub trait PropertySetTrait {
	fn set_from_str(&mut self, value: &str);
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PropertyValue<T> where T: Clone + Debug {
    value: T,
    #[serde(skip)]
    str_value: Option<String>,
}

impl<T> PropertyGetTrait for PropertyValue<T> where T: Display + Clone + Debug {
    fn get_str(&mut self) -> String {
		if let Some(value) = &self.str_value {
			value.clone()
		} else {
        	self.str_value = Some(self.value.to_string());

			self.str_value.clone().unwrap()
		}
    }
}

impl<T> PropertySetTrait for PropertyValue<T> where T: FromStr + Clone + Debug {
	fn set_from_str(&mut self, value: &str) {
		if let Ok(new_value) = T::from_str(value) {
			self.str_value = Some(value.into());
			self.value = new_value;
		}
	}
}

impl<T> PropertySetTrait for PropertyValue<Point<T>> where T: Clone + Debug {

}