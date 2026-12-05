//! Rust port of the bridged exports of `auto-scroll.ts`: `isAtBottom`,
//! `shouldShowScrollButton`, `transcriptSignature`. `shouldAutoScroll` was
//! not bridged (inline object parameter) and stays in JS.
#![forbid(unsafe_code)]

const AT_BOTTOM_THRESHOLD_PX: f64 = 200.0;

/// Port of `isAtBottom` (`auto-scroll.ts:36`).
pub fn is_at_bottom(offset_y: f64, threshold: Option<f64>) -> Result<bool, String> {
    Ok(offset_y <= threshold.unwrap_or(AT_BOTTOM_THRESHOLD_PX))
}

/// Port of `shouldShowScrollButton` (`auto-scroll.ts:41`).
pub fn should_show_scroll_button(offset_y: f64, threshold: Option<f64>) -> Result<bool, String> {
    Ok(!is_at_bottom(offset_y, threshold)?)
}

/// JS `String(number)`: plain decimal below 1e21 / above 1e-6, else exponential.
fn js_number_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    if x == 0.0 {
        return "0".to_string();
    }
    let ax = x.abs();
    if ax >= 1e21 || ax < 1e-6 {
        let sci = format!("{x:e}");
        let (mantissa, exp) = sci.split_once('e').unwrap_or((sci.as_str(), "0"));
        let exp: i32 = exp.parse().unwrap_or(0);
        return format!(
            "{mantissa}e{}{}",
            if exp < 0 { "-" } else { "+" },
            exp.abs()
        );
    }
    format!("{x}")
}

/// Port of `transcriptSignature` (`auto-scroll.ts:76`).
pub fn transcript_signature(
    message_count: f64,
    newest_message_length: f64,
) -> Result<String, String> {
    Ok(format!(
        "{}:{}",
        js_number_string(message_count),
        js_number_string(newest_message_length)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottom_policy() {
        assert!(is_at_bottom(200.0, None).unwrap());
        assert!(!is_at_bottom(201.0, None).unwrap());
        assert_eq!(transcript_signature(3.0, 42.0).unwrap(), "3:42");
    }
}
