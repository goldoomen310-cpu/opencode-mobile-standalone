//! Rust port of `tokenizeLine` (`syntax.ts`). All scanning is on UTF-16 code
//! units, matching JS string indexing.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn is_ident_start(u: u16) -> bool {
    u == b'_' as u16
        || u == b'$' as u16
        || (b'A' as u16..=b'Z' as u16).contains(&u)
        || (b'a' as u16..=b'z' as u16).contains(&u)
}

fn is_ident_part(u: u16) -> bool {
    is_ident_start(u) || (b'0' as u16..=b'9' as u16).contains(&u)
}

fn keyword(word: &str) -> bool {
    "const let var function return if else elif for while do switch case break continue new delete typeof instanceof in of class extends interface type enum namespace import from export await async yield throw try catch finally public private protected static readonly abstract implements void null true false undefined this super get set as def lambda pass raise with global nonlocal assert del print"
        .split_whitespace()
        .any(|k| k == word)
}

fn classify_ident(word: &str, units: &[u16], end: usize) -> &'static str {
    if keyword(word) {
        return "keyword";
    }
    let upper: String = word.chars().map(|c| c.to_ascii_uppercase()).collect();
    if word.encode_utf16().count() > 1
        && upper == word
        && word.as_bytes()[0].is_ascii_uppercase()
        && word
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
    {
        return "constant";
    }
    if word.as_bytes()[0].is_ascii_uppercase() {
        return "type";
    }
    if units.get(end) == Some(&(b'(' as u16)) {
        return "function";
    }
    "plain"
}

/// `NUMBER_RE` anchored at `units[start..]`; returns match length in units.
fn number_match(units: &[u16], start: usize) -> Option<usize> {
    let is_digit = |i: usize| {
        units
            .get(i)
            .is_some_and(|u| (b'0' as u16..=b'9' as u16).contains(u))
    };
    let boundary_ok = |end: usize| !units.get(end).is_some_and(|&u| is_ident_part(u));
    let hex_val = |u: u16| {
        (b'0' as u16..=b'9' as u16).contains(&u)
            || (b'a' as u16..=b'f' as u16).contains(&u)
            || (b'A' as u16..=b'F' as u16).contains(&u)
    };
    // Hex branch first: 0[xX][0-9a-fA-F_]+
    if units.get(start) == Some(&(b'0' as u16))
        && matches!(units.get(start + 1), Some(120) | Some(88))
    {
        let mut i = start + 2;
        while units
            .get(i)
            .is_some_and(|&u| hex_val(u) || u == b'_' as u16)
        {
            i += 1;
        }
        if i > start + 2 && boundary_ok(i) {
            return Some(i - start);
        }
    }
    // Decimal: \d[\d_]*(\.\d+)?([eE][+-]?\d+)?
    if !is_digit(start) {
        return None;
    }
    let mut i = start + 1;
    while units
        .get(i)
        .is_some_and(|&u| (b'0' as u16..=b'9' as u16).contains(&u) || u == b'_' as u16)
    {
        i += 1;
    }
    let plain_end = i;
    let frac_end = if units.get(i) == Some(&(b'.' as u16)) && is_digit(i + 1) {
        let mut j = i + 1;
        while is_digit(j) {
            j += 1;
        }
        Some(j)
    } else {
        None
    };
    // Regex backtracking: fraction form first, then plain form.
    for cand in [frac_end, Some(plain_end)] {
        let Some(cand) = cand else { continue };
        if matches!(units.get(cand), Some(101) | Some(69)) {
            let mut j = cand + 1;
            if matches!(units.get(j), Some(43) | Some(45)) {
                j += 1;
            }
            if is_digit(j) {
                while is_digit(j) {
                    j += 1;
                }
                if boundary_ok(j) {
                    return Some(j - start);
                }
            }
        }
        if boundary_ok(cand) {
            return Some(cand - start);
        }
    }
    None
}

fn scan_string(units: &[u16], start: usize) -> usize {
    let quote = units[start];
    let mut i = start + 1;
    while i < units.len() {
        let u = units[i];
        if u == b'\\' as u16 {
            i += 2;
        } else if u == quote {
            return i + 1;
        } else {
            i += 1;
        }
    }
    units.len()
}

fn is_js_ws_unit(u: u16) -> bool {
    [
        0x20u16, 0x09, 0x0B, 0x0C, 0x0D, 0x0A, 0xA0, 0x1680, 0x2028, 0x2029, 0x202F, 0x205F,
        0x3000, 0xFEFF,
    ]
    .contains(&u)
        || (0x2000..=0x200A).contains(&u)
}

fn string_of(units: &[u16]) -> String {
    String::from_utf16(units).unwrap_or_else(|_| String::from_utf16_lossy(units))
}

/// Port of `tokenizeLine` (`syntax.ts:47`).
pub fn tokenize_line(line: String, language: Option<String>) -> Result<Vec<Value>, String> {
    let units = line.encode_utf16().collect::<Vec<u16>>();
    let hash_comment = language.as_deref().is_some_and(|l| {
        [
            "python", "py", "shell", "bash", "sh", "ruby", "rb", "yaml", "yml",
        ]
        .iter()
        .any(|name| l.eq_ignore_ascii_case(name))
    });
    let mut spans: Vec<(Vec<u16>, &'static str)> = Vec::new();
    let push = |spans: &mut Vec<(Vec<u16>, &'static str)>, slice: &[u16], kind: &'static str| {
        if slice.is_empty() {
            return;
        }
        match spans.last_mut() {
            Some((text, last_kind)) if *last_kind == kind => text.extend_from_slice(slice),
            _ => spans.push((slice.to_vec(), kind)),
        }
    };
    let mut i = 0;
    while i < units.len() {
        let rest = &units[i..];
        if rest.first() == Some(&(b'/' as u16)) && rest.get(1) == Some(&(b'/' as u16)) {
            push(&mut spans, rest, "comment");
            break;
        }
        if rest.first() == Some(&(b'/' as u16)) && rest.get(1) == Some(&(b'*' as u16)) {
            let mut close: Option<usize> = None;
            let mut j = 2;
            while j + 1 < rest.len() {
                if rest[j] == b'*' as u16 && rest[j + 1] == b'/' as u16 {
                    close = Some(j);
                    break;
                }
                j += 1;
            }
            let end = close.map_or(units.len(), |c| i + c + 2);
            push(&mut spans, &units[i..end], "comment");
            i = end;
            continue;
        }
        if rest[0] == b'#' as u16 && (hash_comment || units[..i].iter().all(|&u| is_js_ws_unit(u)))
        {
            push(&mut spans, rest, "comment");
            break;
        }
        let ch = rest[0];
        if ch == b'"' as u16 || ch == b'\'' as u16 || ch == b'`' as u16 {
            let end = scan_string(&units, i);
            push(&mut spans, &units[i..end], "string");
            i = end;
            continue;
        }
        if (b'0' as u16..=b'9' as u16).contains(&ch)
            && let Some(len) = number_match(&units, i)
        {
            push(&mut spans, &units[i..i + len], "number");
            i += len;
            continue;
        }
        if is_ident_start(ch) {
            let mut j = i + 1;
            while j < units.len() && is_ident_part(units[j]) {
                j += 1;
            }
            let word = string_of(&units[i..j]);
            let kind = classify_ident(&word, &units, j);
            push(&mut spans, &units[i..j], kind);
            i = j;
            continue;
        }
        push(&mut spans, &units[i..i + 1], "plain");
        i += 1;
    }
    Ok(spans
        .into_iter()
        .map(|(text, kind)| {
            let mut row = Map::new();
            row.insert("text".to_string(), Value::String(string_of(&text)));
            row.insert("kind".to_string(), Value::String(kind.to_string()));
            Value::Object(row)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes() {
        let out = tokenize_line("const x = 1".into(), None).unwrap();
        assert_eq!(out[0]["kind"], "keyword");
        assert_eq!(
            tokenize_line("// hi".into(), None).unwrap()[0]["kind"],
            "comment"
        );
    }
}
