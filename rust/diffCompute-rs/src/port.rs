//! The Rust port of `diff-compute.ts`: LCS diff with the same size
//! fallbacks, context collapsing, and rendered-line cap as the original.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const MAX_DIFF_LINES: usize = 800;
const MAX_DIFF_CELLS: usize = 250_000;
const MAX_RENDERED_LINES: usize = 600;
const TRUNCATED_SIDE_LINES: usize = 400;

fn split_lines(text: &str) -> Vec<&str> {
    // JS split(/\r?\n/): segments split on \n, one trailing \r consumed.
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

fn diff_line(kind: &str, text: &str) -> Value {
    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String(kind.to_string()));
    obj.insert("text".to_string(), Value::String(text.to_string()));
    Value::Object(obj)
}

fn truncation_marker(total_lines: usize) -> Value {
    diff_line(
        "context",
        &format!(
            "… diff too large to display in full ({total_lines} lines) — view on your computer"
        ),
    )
}

/// Port of `computeDiff` (`diff-compute.ts:34`).
pub fn compute_diff(before: String, after: String) -> Result<Vec<Value>, String> {
    let a = split_lines(&before);
    let b = split_lines(&after);

    if a.len() > MAX_DIFF_LINES || b.len() > MAX_DIFF_LINES || a.len() * b.len() > MAX_DIFF_CELLS {
        let mut result: Vec<Value> = a
            .iter()
            .take(TRUNCATED_SIDE_LINES)
            .map(|text| diff_line("remove", text))
            .collect();
        result.extend(
            b.iter()
                .take(TRUNCATED_SIDE_LINES)
                .map(|text| diff_line("add", text)),
        );
        result.push(truncation_marker(a.len() + b.len()));
        return Ok(result);
    }

    let m = a.len();
    let n = b.len();
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in 1..=m {
        for j in 1..=n {
            dp[i][j] = if a[i - 1] == b[j - 1] {
                dp[i - 1][j - 1] + 1
            } else {
                dp[i - 1][j].max(dp[i][j - 1])
            };
        }
    }

    let mut result: Vec<(String, &str)> = Vec::new();
    let (mut i, mut j) = (m, n);
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && a[i - 1] == b[j - 1] {
            result.push(("context".to_string(), a[i - 1]));
            i -= 1;
            j -= 1;
        } else if j > 0 && (i == 0 || dp[i][j - 1] >= dp[i - 1][j]) {
            result.push(("add".to_string(), b[j - 1]));
            j -= 1;
        } else {
            result.push(("remove".to_string(), a[i - 1]));
            i -= 1;
        }
    }
    result.reverse();

    let mut collapsed: Vec<Value> = Vec::new();
    let mut context_run = 0usize;
    for (kind, text) in &result {
        if kind == "context" {
            context_run += 1;
            if context_run <= 3 {
                collapsed.push(diff_line(kind, text));
            } else if context_run == 4 {
                collapsed.push(diff_line("context", "..."));
            }
        } else {
            context_run = 0;
            collapsed.push(diff_line(kind, text));
        }
    }

    if collapsed.len() > MAX_RENDERED_LINES {
        let total = collapsed.len();
        let mut capped: Vec<Value> = collapsed.into_iter().take(MAX_RENDERED_LINES).collect();
        capped.push(truncation_marker(total));
        return Ok(capped);
    }
    Ok(collapsed)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn basic_add_remove_context() {
        assert_eq!(
            compute_diff("a\nb\nc".to_string(), "a\nx\nc".to_string()).unwrap(),
            vec![
                json!({"type": "context", "text": "a"}),
                json!({"type": "remove", "text": "b"}),
                json!({"type": "add", "text": "x"}),
                json!({"type": "context", "text": "c"})
            ]
        );
    }
}
