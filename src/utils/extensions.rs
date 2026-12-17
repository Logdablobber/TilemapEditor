pub mod vec {
    use extfn::extfn;

    #[extfn]
    pub fn find_pop<T, P: FnMut(&T) -> bool>(mut self: &mut Vec<T>, predicate: P) -> Option<T> {
        let position = self.iter().position(predicate);

        if let Some(position) = position {
            return Some(self.remove(position));
        }

        None
    }

    #[extfn]
    pub fn reorder<T>(mut self: &mut Vec<T>, order: &Vec<usize>) -> Vec<usize>
        where T: Default + Clone
    {
        if self.len() != order.len() {
            panic!("Array and order array had differing lengths");
        }

        let mut old_order = vec![0; self.len()];
        let mut new_items = vec![T::default(); self.len()];

        for i in 0..self.len() {
            let new_index = order[i];

            old_order[new_index] = i;
            new_items[new_index] = self[i].clone();
        }

        *self = new_items;

        old_order
    }
}

pub mod linked_hash_map {
    use std::hash::Hash;

    use extfn::extfn;
    use linked_hash_map::LinkedHashMap;

    #[extfn]
    pub fn reorder<T, Q>(mut self: &mut LinkedHashMap<T, Q>, order: &Vec<usize>)
        where T: Hash + Default + Clone + Eq, Q: Default + Clone
    {
        if self.len() != order.len() {
            panic!("HashMap and order array had differing lengths");
        }

        let entry_vec = self.iter().collect::<Vec<_>>();

        let mut new_items = vec![(T::default(), Q::default()); self.len()];

        for i in 0..self.len() {
            let new_index = order[i];

            let entry = &entry_vec[i];
            new_items[new_index] = (entry.0.clone(), entry.1.clone());
        }

        self.clear();

        for (key, value) in new_items {
            self.insert(key, value);
        }
    }
}

pub mod point {
    use extfn::extfn;
    use iced::{ Point, Vector };
    use num_traits::{ Num, NumCast, ToPrimitive, pow };

    #[extfn]
    pub fn distance_squared<T>(self: &Point<T>, other: &Point<T>) -> T where T: Num + Copy {
        return pow(self.x - other.x, 2) + pow(self.y - other.y, 2);
    }

    #[extfn]
    pub fn as_vector<T>(self: &Point<T>) -> Vector<T> where T: Num + Copy {
        Vector::new(self.x, self.y)
    }

    #[extfn]
    pub fn _as<T: NumCast + Num, Q: ToPrimitive + Copy>(self: &Point<Q>) -> Point<T> {
        Point::new(T::from(self.x).unwrap(), T::from(self.y).unwrap())
    }
}

pub mod size {
    use extfn::extfn;
    use iced::Size;

    #[extfn]
    pub fn convert<T1, T2>(self: &Size<T1>) -> Size<T2> where T2: From<T1> + Copy, T1: Copy {
        Size::new(self.width.into(), self.height.into())
    }
}

pub mod vector {
    use extfn::extfn;
    use iced::{ Point, Vector };

    #[extfn]
    pub fn as_point<T>(self: &Vector<T>) -> Point<T> where T: num_traits::Num + Copy {
        return Point::new(self.x, self.y);
    }
}

pub mod rectangle {
    use extfn::extfn;
    use iced::{ Point, Rectangle };
    use num_traits::Num;

    #[extfn]
    pub fn overlaps(self: &Rectangle, others: Vec<Rectangle>) -> bool {
        for other in others {
            if self.intersects(&other) {
                return true;
            }
        }
        return false;
    }

    #[extfn]
    pub fn get_overlaps(self: &Rectangle, others: Vec<Rectangle>) -> Vec<Rectangle> {
        others
            .iter()
            .filter_map(|other| { self.intersection(other) })
            .collect()
    }

    #[extfn]
    pub fn contains_pt<T>(self: &Rectangle<T>, pt: Point<T>) -> bool
        where T: Num + std::cmp::PartialOrd + Copy
    {
        #[allow(unused_parens)]
        return (
            pt.x >= self.x &&
            pt.y >= self.y &&
            pt.x < self.x + self.width &&
            pt.y < self.y + self.height
        );
    }
}

pub mod color {
    use extfn::extfn;
    use iced::{ Background, Color, widget::canvas::Fill };

    #[extfn]
    pub fn blend_mul(self: &Color, other: &Color) -> Color {
        Color {
            r: self.r * other.r,
            g: self.g * other.g,
            b: self.b * other.b,
            a: self.a * other.a,
        }
    }

    #[extfn]
    pub fn to_fill(self: &Background) -> Fill {
        match self {
            Background::Color(color) => { Fill::from(*color) }
            Background::Gradient(_gradient) => { todo!() }
        }
    }
}

pub mod padding {
    use extfn::extfn;
    use iced::Padding;

    #[extfn]
    pub fn add(self: &Padding, other: &Padding) -> Padding {
        Padding {
            top: self.top + other.top,
            right: self.right + other.right,
            bottom: self.bottom + other.bottom,
            left: self.left + other.left,
        }
    }
}
