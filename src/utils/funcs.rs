

use std::sync::LazyLock;

use num_traits::Num;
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