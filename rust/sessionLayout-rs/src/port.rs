//! Rust port of `composerMaxHeight` (`session-layout.ts`).
#![forbid(unsafe_code)]

const COMPOSER_MAX_HEIGHT: f64 = 120.0;
const COMPOSER_MIN_HEIGHT: f64 = 88.0;

/// JS `Math.max` (NaN propagates).
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b {
        a
    } else if b > a {
        b
    } else if a == 0.0 && a.is_sign_negative() && b.is_sign_negative() {
        -0.0
    } else {
        a.abs()
    }
}

/// JS `Math.min` (NaN propagates).
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b {
        a
    } else if b < a {
        b
    } else if a == 0.0 && (a.is_sign_negative() || b.is_sign_negative()) {
        -0.0
    } else {
        a
    }
}

/// Port of `composerMaxHeight` (`session-layout.ts:12`).
pub fn composer_max_height(
    platform: String,
    window_height: f64,
    keyboard_y: Option<f64>,
    inset_top: f64,
    font_scale: Option<f64>,
) -> Result<f64, String> {
    let Some(keyboard_y) = keyboard_y.filter(|_| platform == "android") else {
        return Ok(COMPOSER_MAX_HEIGHT);
    };
    let visible_height = js_max(
        0.0,
        js_min(window_height, keyboard_y) - js_max(0.0, inset_top),
    );
    let font_scale = font_scale.unwrap_or(1.0);
    let scaled_minimum = (20.0 * js_max(1.0, font_scale) * 2.0 + 20.0).ceil();
    Ok(js_min(
        COMPOSER_MAX_HEIGHT,
        js_max(
            js_max(COMPOSER_MIN_HEIGHT, scaled_minimum),
            visible_height - 250.0,
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composer_bounds() {
        assert_eq!(
            composer_max_height("ios".into(), 800.0, Some(400.0), 47.0, None).unwrap(),
            120.0
        );
        assert_eq!(
            composer_max_height("android".into(), 200.0, Some(150.0), 0.0, None).unwrap(),
            88.0
        );
    }
}
