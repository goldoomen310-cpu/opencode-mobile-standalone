//! Rust port of `path-utils.ts`: `stripTrailingSlash`, `parentOf`, `nameOf`.
//! All slicing is done on UTF-16 code units, matching JS string indexing.
#![forbid(unsafe_code)]

fn units_of(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn string_of(units: &[u16]) -> String {
    String::from_utf16(units).unwrap_or_else(|_| String::from_utf16_lossy(units))
}

/// UTF-16 index of the last `/` or `\`, or -1.
fn last_slash(units: &[u16]) -> i32 {
    units
        .iter()
        .rposition(|&u| u == b'/' as u16 || u == b'\\' as u16)
        .map_or(-1, |i| i as i32)
}

fn is_drive_root(units: &[u16]) -> bool {
    units.len() == 2
        && units[0] < 128
        && (units[0] as u8).is_ascii_alphabetic()
        && units[1] == b':' as u16
}

/// Port of `stripTrailingSlash` (`path-utils.ts:9`).
pub fn strip_trailing_slash(dir: String) -> Result<String, String> {
    let units = units_of(&dir);
    let mut end = units.len();
    while end > 0 && (units[end - 1] == b'/' as u16 || units[end - 1] == b'\\' as u16) {
        end -= 1;
    }
    if end == 0 {
        return Ok(dir);
    }
    Ok(string_of(&units[..end]))
}

fn is_root(units: &[u16]) -> bool {
    (!units.is_empty() && units.iter().all(|&u| u == b'/' as u16 || u == b'\\' as u16))
        || is_drive_root(units)
}

/// Port of `parentOf` (`path-utils.ts:22`).
pub fn parent_of(dir: String) -> Result<serde_json::Value, String> {
    let trimmed = strip_trailing_slash(dir)?;
    let units = units_of(&trimmed);
    if is_root(&units) {
        return Ok(serde_json::Value::Null);
    }
    let last = last_slash(&units);
    if last < 0 {
        return Ok(serde_json::Value::Null);
    }
    let head = &units[..last as usize];
    if head.is_empty() {
        return Ok(serde_json::Value::String(
            if units.first() == Some(&(b'\\' as u16)) {
                "\\".to_string()
            } else {
                "/".to_string()
            },
        ));
    }
    if is_drive_root(head) {
        return Ok(serde_json::Value::String(format!("{}\\", string_of(head))));
    }
    Ok(serde_json::Value::String(string_of(head)))
}

/// Port of `nameOf` (`path-utils.ts:34`).
pub fn name_of(dir: String) -> Result<String, String> {
    let trimmed = strip_trailing_slash(dir)?;
    let units = units_of(&trimmed);
    let last = last_slash(&units);
    if last >= 0 {
        let tail = &units[(last as usize) + 1..];
        if !tail.is_empty() {
            return Ok(string_of(tail));
        }
    }
    Ok(trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_parts() {
        assert_eq!(parent_of("/a/b/c".into()).unwrap().as_str(), Some("/a/b"));
        assert_eq!(parent_of("/".into()).unwrap(), serde_json::Value::Null);
        assert_eq!(parent_of("C:\\a".into()).unwrap().as_str(), Some("C:\\"));
        assert_eq!(name_of("/a/b/".into()).unwrap(), "b");
        assert_eq!(strip_trailing_slash("/a/b///".into()).unwrap(), "/a/b");
        assert_eq!(strip_trailing_slash("/".into()).unwrap(), "/");
    }
}
