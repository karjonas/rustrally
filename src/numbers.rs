//! Numbers as the original calculates with them.

/// Without the fraction. What does not fit becomes the lowest number, like on the old processors.
pub fn to_int(value: f64) -> i32 {
    if value > i32::MIN as f64 - 1.0 && value < i32::MAX as f64 + 1.0 { value as i32 } else { i32::MIN }
}

/// Rounds x.5 and more up; negative values lose their fraction.
pub fn round_positive(value: f64) -> i32 {
    if value - to_int(value) as f64 >= 0.5 { to_int(value + 1.0) } else { to_int(value) }
}

const DEGREE: f64 = 0.01745329251994444;

/// Angles are in degrees and grow anticlockwise. A car at angle 0 points up the screen, so the front
/// of a car is at its angle + 180.
pub fn sin_degrees(angle: f64) -> f64 {
    libm::sin(angle * DEGREE)
}

pub fn cos_degrees(angle: f64) -> f64 {
    libm::cos(angle * DEGREE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_does_not_fit_is_the_lowest_number() {
        assert_eq!(to_int(-1.9), -1);
        assert_eq!(to_int(2147483647.5), i32::MAX);
        for value in [2147483648.0, -2147483649.0, f64::NAN, f64::INFINITY] {
            assert_eq!(to_int(value), i32::MIN);
        }
    }
}
