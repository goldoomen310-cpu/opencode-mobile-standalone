//! Rust port of `keyboard-offset.ts` functions.
#![forbid(unsafe_code)]

/// Port of `keyboardPadding` (`keyboard-offset.ts:13`).
pub fn keyboard_padding(platform: String, keyboard_height: f64) -> Result<f64, String> {
    if platform != "android" {
        return Ok(0.0);
    }
    // JS `Math.max(0, keyboardHeight)`: NaN propagates.
    if keyboard_height.is_nan() {
        return Ok(f64::NAN);
    }
    Ok(if keyboard_height > 0.0 {
        keyboard_height
    } else {
        0.0
    })
}

/// Port of `keyboardVerticalOffset` (`keyboard-offset.ts:18`).
pub fn keyboard_vertical_offset(platform: String, _inset_top: f64) -> Result<f64, String> {
    Ok(if platform == "ios" { 90.0 } else { 0.0 })
}

/// Port of `jsKeyboardPaddingApplies` (`keyboard-offset.ts:27`).
pub fn js_keyboard_padding_applies(
    platform: String,
    api_level: serde_json::Value,
) -> Result<bool, String> {
    if platform != "android" {
        return Ok(false);
    }
    match crate::js::as_number(&api_level) {
        // `typeof apiLevel === "number"` in the source; anything else is false.
        Some(level) => Ok(level < 35.0),
        None => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padding_rules() {
        assert_eq!(keyboard_padding("android".into(), 120.0).unwrap(), 120.0);
        assert_eq!(keyboard_padding("ios".into(), 120.0).unwrap(), 0.0);
        assert_eq!(keyboard_vertical_offset("ios".into(), 0.0).unwrap(), 90.0);
        assert!(js_keyboard_padding_applies("android".into(), serde_json::json!(34)).unwrap());
        assert!(!js_keyboard_padding_applies("android".into(), serde_json::json!("34")).unwrap());
    }
}
