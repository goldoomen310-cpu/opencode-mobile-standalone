//! Rust port of the pure exports of `infinite.ts`: `classifyOpenCodeError`,
//! `parseProxyList`. The async fetch/probe functions stay in JS.
#![forbid(unsafe_code)]

fn has(lower: &str, needle: &str) -> bool {
    lower.contains(needle)
}

fn status_429(lower: &str) -> bool {
    // /status(Code)?[=: ]*429/ on the lowercased text.
    let mut from = 0;
    while let Some(rel) = lower[from..].find("status") {
        let mut i = from + rel + "status".len();
        if lower[i..].starts_with("code") {
            i += 4;
        }
        while matches!(
            lower.as_bytes().get(i),
            Some(b'=') | Some(b':') | Some(b' ')
        ) {
            i += 1;
        }
        if lower[i..].starts_with("429") {
            return true;
        }
        from = from + rel + 1;
    }
    false
}

/// Port of `classifyOpenCodeError` (`infinite.ts:21`).
pub fn classify_open_code_error(message: String) -> Result<String, String> {
    if message.is_empty() {
        return Ok("noop".to_string());
    }
    let lower = message.to_lowercase();
    let noop = [
        "context_length_exceeded",
        "maximum context length",
        "context window",
        "invalid_api_key",
        "authentication_error",
        "model_not_found",
    ];
    if noop.iter().any(|n| has(&lower, n)) {
        return Ok("noop".to_string());
    }
    let rotate = [
        "usage limit",
        "quota exceeded",
        "daily limit",
        "monthly limit",
        "credit balance",
        "insufficient_quota",
        "billing",
    ];
    if rotate.iter().any(|n| has(&lower, n)) || has(&lower, "free-tier") || has(&lower, "free tier")
    {
        return Ok("rotate".to_string());
    }
    if has(&lower, "rate limit")
        || has(&lower, "rate_limit_exceeded")
        || has(&lower, "too many requests")
        || status_429(&lower)
        || has(&lower, "http 429")
    {
        return Ok("ask".to_string());
    }
    Ok("noop".to_string())
}

/// Try the proxy regex at byte position `start` in `line` (chars are ASCII
/// for every relevant class; positions are byte offsets into `line`).
fn match_at(line: &str, start: usize) -> Option<String> {
    let bytes = line.as_bytes();
    let mut i = start;
    // Optional scheme, as the regex's greedy optional group tries first.
    if line[i..].len() >= 7 && line[i..i + 7].eq_ignore_ascii_case("http://") {
        i += 7;
    } else if line[i..].len() >= 8 && line[i..i + 8].eq_ignore_ascii_case("https://") {
        i += 8;
    }
    let ip_start = i;
    let mut cur = i;
    for part in 0..4 {
        // Try longest octet first, then shorter (regex backtracking).
        let digit_run = {
            let mut j = cur;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            j - cur
        };
        if digit_run == 0 {
            return None;
        }
        let mut advanced = None;
        for take in (1..=digit_run.min(3)).rev() {
            let after = cur + take;
            if part < 3 {
                if bytes.get(after) == Some(&b'.') {
                    advanced = Some(after + 1);
                    break;
                }
            } else if bytes.get(after) == Some(&b':') {
                advanced = Some(after);
                break;
            }
        }
        cur = advanced?;
    }
    let port_start = cur + 1;
    let mut j = port_start;
    while j < bytes.len() && bytes[j].is_ascii_digit() {
        j += 1;
    }
    let run = j - port_start;
    if run < 2 {
        return None;
    }
    let take = run.min(5);
    Some(line[ip_start..port_start + take].to_string())
}

/// Port of `parseProxyList` (`infinite.ts:31`).
pub fn parse_proxy_list(raw: String) -> Result<Vec<String>, String> {
    let mut seen: Vec<String> = Vec::new();
    for line in raw.split('\n') {
        let trimmed = line.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut found: Option<String> = None;
        let mut start = 0;
        while start < trimmed.len() {
            if let Some(m) = match_at(trimmed, start) {
                found = Some(m);
                break;
            }
            start += trimmed[start..].chars().next().map_or(1, |c| c.len_utf8());
        }
        if let Some(m) = found {
            let normalized = format!("http://{m}");
            if !seen.contains(&normalized) {
                seen.push(normalized);
            }
        }
    }
    Ok(seen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_and_parse() {
        assert_eq!(
            classify_open_code_error("quota exceeded".into()).unwrap(),
            "rotate"
        );
        assert_eq!(classify_open_code_error("HTTP 429".into()).unwrap(), "ask");
        assert_eq!(
            parse_proxy_list("1.2.3.4:8080".into()).unwrap(),
            vec!["http://1.2.3.4:8080"]
        );
    }
}
