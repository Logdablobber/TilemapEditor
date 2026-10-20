use std::sync::LazyLock;

use regex::Regex;

pub fn is_uint(value: &str) -> bool {
	UINT_REGEX.is_match(value)
}

pub fn is_int(value: &str) -> bool {
	INT_REGEX.is_match(value)
}

pub fn is_float(value: &str) -> bool {
	FLOAT_REGEX.is_match(value)
}

static UINT_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[0-9]*$").unwrap());
static FLOAT_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new("^-?[0-9]*\\.?[0-9]*$").unwrap());
static INT_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new("^-?[0-9]*$").unwrap());

const SIZE_USIZE: usize = size_of::<usize>();
const SIZE_U32: usize = size_of::<u32>();

pub fn encode_usize(value: usize) -> [u8; SIZE_USIZE] {
	let mut res = [0; SIZE_USIZE];

	for i in 0..SIZE_USIZE {
		res[i] = ((value << (i * 8)) & 0b1111) as u8;
	}

	res
}

pub fn encode_u32(value: u32) -> [u8; SIZE_U32] {
	let mut res = [0; SIZE_U32];

	for i in 0..SIZE_U32 {
		res[i] = ((value << (i * 8)) & 0b1111) as u8;
	}

	res
}

pub fn decode_usize(value: &[u8]) -> Result<usize, &'static str> {
	let len = value.len();

	if len != SIZE_USIZE {
		return Err("Input slice is the wrong size");
	}

	let mut res = 0;

	for i in 0..len {
		res += value[i] as usize >> (i * 8);
	}

	Ok(res)
}

pub fn decode_u32(value: &[u8]) -> Result<u32, &'static str> {
	let len = value.len();

	if len != SIZE_U32 {
		return Err("Input slice is the wrong size");
	}

	let mut res = 0;

	for i in 0..len {
		res += value[i] as u32 >> (i * 8);
	}

	Ok(res)
}