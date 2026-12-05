#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryAction {
    Rotate,
    Ask,
    Noop,
}

pub fn classify_infinite_error(message: &str) -> RecoveryAction {
    let lower = message.to_ascii_lowercase();
    if lower.is_empty()
        || lower.contains("context_length_exceeded")
        || lower.contains("maximum context length")
        || lower.contains("context window")
        || lower.contains("invalid_api_key")
        || lower.contains("authentication_error")
        || lower.contains("model_not_found")
    {
        return RecoveryAction::Noop;
    }

    if lower.contains("usage limit")
        || lower.contains("quota exceeded")
        || lower.contains("free-tier")
        || lower.contains("free tier")
        || lower.contains("daily limit")
        || lower.contains("monthly limit")
        || lower.contains("credit balance")
        || lower.contains("insufficient_quota")
        || lower.contains("billing")
    {
        return RecoveryAction::Rotate;
    }

    if lower.contains("rate limit")
        || lower.contains("rate_limit_exceeded")
        || lower.contains("too many requests")
        || lower.contains("http 429")
        || lower.contains("429")
    {
        return RecoveryAction::Ask;
    }

    RecoveryAction::Noop
}

pub fn parse_pair_input(raw: &str) -> (String, Option<String>, Option<u16>) {
    let trimmed = raw.trim();
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.len() == 2 {
        let first = parts[0];
        let second = parts[1];
        if let Some((h, p)) = first.split_once(':') {
            return (second.to_string(), Some(h.to_string()), p.parse::<u16>().ok());
        }
        if first.len() == 6 {
            if let Ok(port) = second.parse::<u16>() {
                return (first.to_string(), None, Some(port));
            }
        }
    }
    if let Some((code, port_str)) = trimmed.split_once(':') {
        if code.len() == 6 {
            return (code.to_string(), None, port_str.parse::<u16>().ok());
        }
    }
    (trimmed.to_string(), None, None)
}

pub fn format_exec_raw(stdout: &str, stderr: &str, exit_code: i32) -> String {
    let mut out = String::new();
    if !stdout.is_empty() {
        out.push_str(stdout);
    }
    if !stderr.is_empty() {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(stderr);
    }
    if exit_code != 0 {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&format!("[exit:{}]\n", exit_code));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_errors() {
        assert_eq!(classify_infinite_error("Usage limit reached"), RecoveryAction::Rotate);
        assert_eq!(classify_infinite_error("HTTP 429 Too Many Requests"), RecoveryAction::Ask);
        assert_eq!(classify_infinite_error("context_length_exceeded"), RecoveryAction::Noop);
    }

    #[test]
    fn parses_pair_inputs() {
        assert_eq!(parse_pair_input("482910"), ("482910".into(), None, None));
        assert_eq!(parse_pair_input("482910:37455"), ("482910".into(), None, Some(37455)));
        assert_eq!(
            parse_pair_input("127.0.0.1:37455 482910"),
            ("482910".into(), Some("127.0.0.1".into()), Some(37455))
        );
    }

    #[test]
    fn formats_exec_raw_output() {
        assert_eq!(format_exec_raw("ok\n", "", 0), "ok\n");
        assert_eq!(format_exec_raw("out", "err", 2), "out\nerr\n[exit:2]\n");
    }
}
