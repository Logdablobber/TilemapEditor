pub fn clamp_f32(min: f32, max: f32, value: f32) -> f32 {
	if value <= min { return min; }

	if value >= max { return max; }

	return value;
}

pub fn clamp_f64(min: f64, max: f64, value: f64) -> f64 {
	if value <= min { return min; }

	if value >= max { return max; }

	return value;
}