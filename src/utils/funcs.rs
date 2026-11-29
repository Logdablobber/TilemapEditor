use std::{ ops::{ AddAssign, BitAnd, Shl, Shr }, sync::LazyLock };

use num_traits::{ AsPrimitive, FromPrimitive, Num };
use regex::Regex;

const MAX_DIGITS: usize = 8;

pub fn is_uint(value: &str) -> bool {
    value.len() <= MAX_DIGITS && UINT_REGEX.is_match(value)
}

pub fn is_int(value: &str) -> bool {
    value.len() <= MAX_DIGITS && INT_REGEX.is_match(value)
}

pub fn is_float(value: &str) -> bool {
    value.len() <= MAX_DIGITS && FLOAT_REGEX.is_match(value)
}

static UINT_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[0-9]*$").unwrap());
static FLOAT_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new("^-?[0-9]*\\.?[0-9]*$").unwrap());
static INT_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new("^-?[0-9]*$").unwrap());

// TODO: make this use const expressions
pub fn encode<T>(value: T) -> Vec<u8>
    where
        T: Num + FromPrimitive + Shl<T> + Copy,
        <T as Shl<T>>::Output: BitAnd<T>,
        <<T as Shl<T>>::Output as BitAnd<T>>::Output: AsPrimitive<u8>
{
    let mut res = vec![0; size_of::<T>()];

    let bit_and: T = T::from_u8(0b1111).unwrap();

    for i in 0..size_of::<T>() {
        res[i] = ((value << T::from_usize(i * 8).unwrap()) & bit_and).as_();
    }

    res
}

pub fn decode<T>(data: &[u8]) -> Result<T, &'static str>
    where
        T: Num + FromPrimitive + Shr<T> + AddAssign + Copy + 'static,
        <T as Shr<T>>::Output: AsPrimitive<T>
{
    let len = data.len();

    if len != size_of::<T>() {
        return Err("Input slice is the wrong size");
    }

    let mut res: T = T::from_u8(0).unwrap();

    for i in 0..size_of::<T>() {
        res += (T::from_u8(data[i]).unwrap() >> T::from_usize(i * 8).unwrap()).as_();
    }

    Ok(res)
}
