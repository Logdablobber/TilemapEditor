pub fn clamp_f32(min: f32, max: f32, value: f32) -> f32 {
    if value <= min {
        return min;
    }

    if value >= max {
        return max;
    }

    return value;
}
