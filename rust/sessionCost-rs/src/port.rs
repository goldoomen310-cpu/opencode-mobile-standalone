//! Rust port of `formatSessionCost` (`session-cost.ts`). `sessionCost` and
//! `sessionCostText` were not bridged (Pick-typed parameter) and stay in JS.
#![forbid(unsafe_code)]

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

/// JS `Number.prototype.toFixed(digits)` for small digit counts: exact
/// decimal rounding of the binary value, halves away from zero.
fn js_to_fixed(x: f64, digits: u32) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    if x.abs() >= 1e21 {
        return js_number_string(x);
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let bits = x.abs().to_bits();
    let raw_exp = ((bits >> 52) & 0x7FF) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    let (mantissa, exp): (u128, i32) = if raw_exp == 0 {
        (frac as u128, -1074)
    } else {
        (((frac | (1u64 << 52)) as u128), raw_exp - 1075)
    };
    let factor: u128 = 10u128.pow(digits);
    let scaled = mantissa * factor;
    let n: u128 = if exp >= 0 {
        scaled << exp as u32
    } else {
        let shift = (-exp) as u32;
        if shift > 127 {
            0
        } else {
            let divisor: u128 = 1 << shift;
            let q = scaled / divisor;
            let r = scaled % divisor;
            if r * 2 >= divisor { q + 1 } else { q }
        }
    };
    let unit = 10u128.pow(digits);
    let int_part = n / unit;
    let frac_part = n % unit;
    if digits == 0 {
        format!("{sign}{int_part}")
    } else {
        format!(
            "{sign}{int_part}.{frac_part:0width$}",
            width = digits as usize
        )
    }
}

/// Port of `formatSessionCost` (`session-cost.ts:29`).
pub fn format_session_cost(cost: f64) -> Result<String, String> {
    if cost >= 1.0 {
        return Ok(format!("${}", js_to_fixed(cost, 2)));
    }
    let fixed = js_to_fixed(cost, 4);
    let trimmed = fixed.trim_end_matches('0');
    let text = trimmed.strip_suffix('.').unwrap_or(trimmed);
    let mut text = text.to_string();
    // `/^\d+\.\d$/` — digits, dot, single digit.
    let single_decimal = {
        let mut parts = text.split('.');
        let int_ok = parts
            .next()
            .is_some_and(|a| !a.is_empty() && a.bytes().all(|b| b.is_ascii_digit()));
        let frac_ok = parts
            .next()
            .is_some_and(|b| b.len() == 1 && b.bytes().all(|c| c.is_ascii_digit()));
        int_ok && frac_ok && parts.next().is_none()
    };
    if single_decimal {
        text.push('0');
    }
    Ok(format!("${text}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_costs() {
        assert_eq!(format_session_cost(0.0143).unwrap(), "$0.0143");
        assert_eq!(format_session_cost(0.1).unwrap(), "$0.10");
        assert_eq!(format_session_cost(1.0).unwrap(), "$1.00");
        assert_eq!(format_session_cost(0.0).unwrap(), "$0");
    }
}
