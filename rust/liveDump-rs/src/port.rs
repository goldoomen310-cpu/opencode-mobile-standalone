//! Pure core logic for the virtual live-dump sandbox.
//!
//! Canonical Rust implementation of the algorithms that the Android glue
//! mirrors: package sanitization/validation, APK fingerprinting, /proc maps
//! range selection, capped read/drain planning, sandbox path guards,
//! SHA256SUMS parsing, and the dump manifest schema. Everything here is
//! filesystem- and Android-free (plain data in, plain data out) so it is
//! unit-testable on the host and reusable from JS (wasm-bindgen in lib.rs)
//! or a future JNI cdylib bridge; the Kotlin adapters
//! (`modules/virtual-runtime`, `SandboxControl`) only own the Android
//! framework calls (DexClassLoader, PackageManager, ProcessBuilder,
//! HttpURLConnection) and keep these semantics.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_SAMPLE: usize = 64;
pub const MAX_READ_BYTES: u64 = 1_000_000;
pub const MAX_OUTPUT_BYTES: usize = 64 * 1024;

// ---------------------------------------------------------- package names

/// Replaces every char outside `[A-Za-z0-9._-]` with `_` (dump dir names).
pub fn sanitize_package(package: &str) -> String {
    package
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Shell-safe package validation (trimmed, non-empty, allowed chars only).
pub fn is_valid_package(package: &str) -> bool {
    let package = package.trim();
    !package.is_empty()
        && package
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'-')
}

/// `<sanitized-pkg>-<stamp>` dump directory name.
pub fn dump_dir_name(package: &str, stamp: &str) -> String {
    format!("{}-{}", sanitize_package(package), stamp)
}

/// Whether `name` looks like a dump dir for `package`.
pub fn is_dump_dir_for(name: &str, package: &str) -> bool {
    name.starts_with(&format!("{}-", sanitize_package(package)))
}

// ------------------------------------------------------------- fingerprint

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZipEntryInput {
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fingerprint {
    pub dex_files: Vec<String>,
    pub dex_count: usize,
    pub native_libs: Vec<String>,
    pub native_lib_count: usize,
    pub has_global_metadata: bool,
    pub lua_like_asset_count: usize,
    pub engine_guess: String,
}

fn base_name(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

fn is_dex_name(base: &str) -> bool {
    let Some(rest) = base.strip_prefix("classes") else {
        return false;
    };
    let Some(middle) = rest.strip_suffix(".dex") else {
        return false;
    };
    middle.bytes().all(|b| b.is_ascii_digit())
}

fn is_native_lib_entry(name: &str) -> bool {
    name.starts_with("lib/") && name.ends_with(".so") && name.matches('/').count() >= 2
}

/// Fingerprints APK entries (names only; sizes unused beyond presence).
/// Sample lists are capped at [MAX_SAMPLE], mirroring the Kotlin adapter.
pub fn fingerprint_entries(entries: &[ZipEntryInput]) -> Fingerprint {
    let mut dex_files: Vec<String> = Vec::new();
    let mut native_libs: Vec<String> = Vec::new();
    let mut seen_libs: HashSet<String> = HashSet::new();
    let mut has_global_metadata = false;
    let mut lua_like_asset_count: usize = 0;

    for entry in entries {
        let base = base_name(&entry.name);
        if is_dex_name(base) {
            if dex_files.len() < MAX_SAMPLE {
                dex_files.push(base.to_string());
            }
        } else if is_native_lib_entry(&entry.name) {
            if seen_libs.insert(base.to_string()) && native_libs.len() < MAX_SAMPLE {
                native_libs.push(base.to_string());
            }
        } else if base == "global-metadata.dat" {
            has_global_metadata = true;
        } else if entry.name.starts_with("assets/")
            && (entry.name.ends_with(".lua") || entry.name.ends_with(".luau"))
        {
            lua_like_asset_count += 1;
        }
    }

    let has = |lib: &str| seen_libs.contains(lib);
    let engine_guess = if has("libil2cpp.so") {
        "unity-il2cpp"
    } else if has("libroblox.so") {
        "roblox-luau"
    } else if has("libcocos2dcpp.so") {
        "cocos2d-x"
    } else if has("libgodot.so") {
        "godot"
    } else if has("libunity.so") {
        "unity"
    } else if !seen_libs.is_empty() && !dex_files.is_empty() {
        "mixed"
    } else if !seen_libs.is_empty() {
        "native"
    } else {
        "java"
    };

    Fingerprint {
        dex_count: dex_files.len(),
        native_lib_count: native_libs.len(),
        dex_files,
        native_libs,
        has_global_metadata,
        lua_like_asset_count,
        engine_guess: engine_guess.to_string(),
    }
}

// ------------------------------------------------------------------- maps

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseMapsInput {
    pub text: String,
    pub lib_names: Vec<String>,
    pub max_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapRange {
    pub start: u64,
    pub end: u64,
    pub copy_len: u64,
    pub perms: String,
    pub pathname: String,
    pub basename: String,
}

/// Selects readable ranges of the named libraries from /proc/self/maps text,
/// truncating the final range at the cumulative `max_bytes` cap.
pub fn parse_maps(input: &ParseMapsInput) -> Vec<MapRange> {
    let wanted: HashSet<&str> = input.lib_names.iter().map(String::as_str).collect();
    let mut remaining = input.max_bytes;
    let mut out = Vec::new();
    for line in input.text.lines() {
        if remaining == 0 {
            break;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 6 {
            continue;
        }
        let Some((start_s, end_s)) = fields[0].split_once('-') else {
            continue;
        };
        let (Ok(start), Ok(end)) = (
            u64::from_str_radix(start_s, 16),
            u64::from_str_radix(end_s, 16),
        ) else {
            continue;
        };
        if end <= start {
            continue;
        }
        if !fields[1].contains('r') {
            continue;
        }
        let pathname = fields[5..].join(" ");
        let basename = base_name(&pathname);
        if !wanted.contains(basename) {
            continue;
        }
        let copy_len = (end - start).min(remaining);
        remaining -= copy_len;
        let basename = basename.to_string();
        out.push(MapRange {
            start,
            end,
            copy_len,
            perms: fields[1].to_string(),
            pathname,
            basename,
        });
    }
    out
}

// -------------------------------------------------------------- capped IO

/// Byte buffer that retains at most `cap` bytes and flags overflow.
/// The drain loops keep consuming input past the cap so writers never block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CappedBuffer {
    cap: usize,
    buf: Vec<u8>,
    overflowed: bool,
}

impl CappedBuffer {
    pub fn new(cap: usize) -> Self {
        CappedBuffer {
            cap,
            buf: Vec::new(),
            overflowed: false,
        }
    }

    pub fn push_chunk(&mut self, chunk: &[u8]) {
        if chunk.is_empty() {
            return;
        }
        let room = self.cap.saturating_sub(self.buf.len());
        let take = room.min(chunk.len());
        self.buf.extend_from_slice(&chunk[..take]);
        if take < chunk.len() {
            self.overflowed = true;
        }
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    pub fn is_overflowed(&self) -> bool {
        self.overflowed
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf
    }

    pub fn text_lossy(&self) -> String {
        String::from_utf8_lossy(&self.buf).into_owned()
    }
}

/// Clamps a requested read cap to `1..=MAX_READ_BYTES` (0 means "default-ish
/// smallest", never an unbounded read).
pub fn clamp_read_cap(requested: u64) -> u64 {
    requested.clamp(1, MAX_READ_BYTES)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadPlan {
    pub wanted: u64,
    pub truncated: bool,
}

/// Bytes to read for a file of `file_len` under `cap`, and whether the
/// result is truncated. Reads one byte past the cap to detect truncation.
pub fn read_plan(file_len: u64, cap: u64) -> ReadPlan {
    ReadPlan {
        wanted: file_len.min(cap.saturating_add(1)),
        truncated: file_len > cap,
    }
}

// ------------------------------------------------------------------ paths

fn apply_components(stack: &mut Vec<String>, path: &str) {
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            other => stack.push(other.to_string()),
        }
    }
}

fn normalize_absolute(path: &str) -> Vec<String> {
    let mut stack = Vec::new();
    apply_components(&mut stack, path);
    stack
}

fn render_absolute(stack: &[String]) -> String {
    if stack.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", stack.join("/"))
    }
}

/// Lexically resolves `subpath` under absolute `root`, rejecting any result
/// that escapes the root (including `..` traversal and absolute paths
/// outside it). Mirrors the canonical-path guard in the adapters.
pub fn resolve_inside(root: &str, subpath: &str) -> Result<String, String> {
    let root_stack = normalize_absolute(root);
    let candidate = if subpath.starts_with('/') {
        normalize_absolute(subpath)
    } else {
        let mut stack = root_stack.clone();
        apply_components(&mut stack, subpath);
        stack
    };
    if candidate.len() >= root_stack.len() && candidate[..root_stack.len()] == root_stack[..] {
        Ok(render_absolute(&candidate))
    } else {
        Err(format!("path escapes the sandbox: {subpath}"))
    }
}

/// Zip-entry safety: the entry must resolve inside the extraction root.
pub fn is_safe_zip_entry(root: &str, entry_name: &str) -> bool {
    resolve_inside(root, entry_name).is_ok()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveInput {
    pub root: String,
    pub subpath: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveOutput {
    pub ok: bool,
    pub path: Option<String>,
    pub error: Option<String>,
}

pub fn resolve_inside_wrapped(input: &ResolveInput) -> ResolveOutput {
    match resolve_inside(&input.root, &input.subpath) {
        Ok(path) => ResolveOutput {
            ok: true,
            path: Some(path),
            error: None,
        },
        Err(error) => ResolveOutput {
            ok: false,
            path: None,
            error: Some(error),
        },
    }
}

// ----------------------------------------------------------------- assets

pub fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sha256Line {
    pub sha: String,
    pub path: String,
}

/// Parses SHA256SUMS text (`<hex>  <path>` / `<hex> *<path>` lines).
/// Blank lines, comments, and lines without a path are skipped, mirroring
/// the Kotlin verifier. Digests are normalized to lowercase.
pub fn parse_sha256sums(text: &str) -> Vec<Sha256Line> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some(split) = line.find(|c: char| c.is_ascii_whitespace()) else {
            continue;
        };
        let sha = line[..split].to_ascii_lowercase();
        let rest = line[split..].trim_start();
        let path = rest.strip_prefix('*').unwrap_or(rest);
        if path.is_empty() {
            continue;
        }
        out.push(Sha256Line {
            sha,
            path: path.to_string(),
        });
    }
    out
}

// --------------------------------------------------------------- manifest

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DumpManifest {
    pub package_name: String,
    pub version_name: String,
    pub version_code: u64,
    pub target_sdk: u32,
    pub debuggable: bool,
    pub created_at: u64,
    pub duration_ms: u64,
    pub dex_count: usize,
    pub lib_count: usize,
    pub lua_like_asset_count: usize,
    pub native_bytes: u64,
    pub total_bytes: u64,
    pub fingerprint: Fingerprint,
    pub errors: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str) -> ZipEntryInput {
        ZipEntryInput {
            name: name.to_string(),
            size: 0,
        }
    }

    #[test]
    fn sanitize_and_validate_packages() {
        assert_eq!(sanitize_package("com.example.game"), "com.example.game");
        assert_eq!(sanitize_package("a/b c:d"), "a_b_c_d");
        assert!(is_valid_package("com.example.game"));
        assert!(is_valid_package("  com.example.game  "));
        assert!(!is_valid_package(""));
        assert!(!is_valid_package("   "));
        assert!(!is_valid_package("com.example.game; rm -rf /"));
        assert!(!is_valid_package("com/example"));
    }

    #[test]
    fn fingerprint_detects_engines() {
        let unity = fingerprint_entries(&[
            entry("classes.dex"),
            entry("lib/arm64-v8a/libil2cpp.so"),
            entry("assets/bin/Data/Managed/Metadata/global-metadata.dat"),
        ]);
        assert_eq!(unity.engine_guess, "unity-il2cpp");
        assert!(unity.has_global_metadata);
        assert_eq!(unity.dex_count, 1);

        let roblox = fingerprint_entries(&[entry("lib/arm64-v8a/libroblox.so")]);
        assert_eq!(roblox.engine_guess, "roblox-luau");

        let cocos = fingerprint_entries(&[
            entry("classes.dex"),
            entry("lib/arm64-v8a/libcocos2dcpp.so"),
        ]);
        assert_eq!(cocos.engine_guess, "cocos2d-x");

        let java_only = fingerprint_entries(&[entry("classes.dex"), entry("classes2.dex")]);
        assert_eq!(java_only.engine_guess, "java");
        assert_eq!(java_only.dex_count, 2);

        let mixed = fingerprint_entries(&[
            entry("classes.dex"),
            entry("lib/arm64-v8a/libfoo.so"),
            entry("lib/arm64-v8a/libfoo.so"),
            entry("assets/scripts/main.luau"),
            entry("assets/scripts/util.lua"),
        ]);
        assert_eq!(mixed.engine_guess, "mixed");
        assert_eq!(mixed.native_lib_count, 1);
        assert_eq!(mixed.lua_like_asset_count, 2);
    }

    #[test]
    fn fingerprint_dex_name_edges() {
        assert!(is_dex_name("classes.dex"));
        assert!(is_dex_name("classes12.dex"));
        assert!(!is_dex_name("classesA.dex"));
        assert!(!is_dex_name("myclasses.dex"));
        assert!(!is_dex_name("classes.dex.bak"));
    }

    #[test]
    fn maps_selection_caps_and_filters() {
        let text = concat!(
            "7f000000-7f001000 r-xp 00000000 00:00 0                          /data/app/x/libfoo.so\n",
            "7f001000-7f002000 rw-p 00001000 00:00 0                          /data/app/x/libfoo.so\n",
            "7f002000-7f003000 r--p 00000000 00:00 0                          /data/app/x/libbar.so\n",
            "7f003000-7f004000 -w-p 00000000 00:00 0                          /data/app/x/libfoo.so\n",
            "7f004000-7f005000 r--p 00000000 00:00 0                          [anon:libc_malloc]\n",
            "garbage line\n",
        );
        let input = ParseMapsInput {
            text: text.to_string(),
            lib_names: vec!["libfoo.so".to_string(), "libbar.so".to_string()],
            max_bytes: 0x1800,
        };
        let ranges = parse_maps(&input);
        // libfoo r-x (0x1000) + libfoo rw (0x800 of 0x1000 cap-truncated);
        // libbar range never reached because the cap is exhausted.
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0].copy_len, 0x1000);
        assert_eq!(ranges[1].copy_len, 0x800);
        assert_eq!(ranges[1].basename, "libfoo.so");
        assert_eq!(ranges[0].start, 0x7f00_0000);
    }

    #[test]
    fn capped_buffer_overflows_safely() {
        let mut buf = CappedBuffer::new(4);
        buf.push_chunk(b"ab");
        assert!(!buf.is_overflowed());
        buf.push_chunk(b"cdef");
        assert!(buf.is_overflowed());
        assert_eq!(buf.as_bytes(), b"abcd");
        assert_eq!(buf.text_lossy(), "abcd");
        buf.push_chunk(b"");
        assert_eq!(buf.len(), 4);
    }

    #[test]
    fn read_plans_are_bounded() {
        assert_eq!(clamp_read_cap(0), 1);
        assert_eq!(clamp_read_cap(999_999_999), MAX_READ_BYTES);
        assert_eq!(
            read_plan(100, 256),
            ReadPlan {
                wanted: 100,
                truncated: false
            }
        );
        assert_eq!(
            read_plan(1000, 256),
            ReadPlan {
                wanted: 257,
                truncated: true
            }
        );
    }

    #[test]
    fn resolve_inside_guards_traversal() {
        assert_eq!(
            resolve_inside("/data/root", "virtual-data/a.txt").unwrap(),
            "/data/root/virtual-data/a.txt"
        );
        assert_eq!(
            resolve_inside("/data/root", "a/../b").unwrap(),
            "/data/root/b"
        );
        assert_eq!(resolve_inside("/data/root", "").unwrap(), "/data/root");
        assert!(resolve_inside("/data/root", "../etc/passwd").is_err());
        assert!(resolve_inside("/data/root", "a/../../etc/passwd").is_err());
        assert!(resolve_inside("/data/root", "/etc/passwd").is_err());
        assert_eq!(
            resolve_inside("/data/root", "/data/root/ok.txt").unwrap(),
            "/data/root/ok.txt"
        );
        assert!(is_safe_zip_entry("/tmp/stage", "tools/libfrida-gadget.so"));
        assert!(!is_safe_zip_entry("/tmp/stage", "../evil.so"));
        assert!(!is_safe_zip_entry("/tmp/stage", "/tmp/evil.so"));
    }

    #[test]
    fn sha256sums_parsing() {
        let text = "# comment\nABCDEF  tools/libfrida-gadget.so\n\n0123 *scripts/dump-all.js\nmalformed-line\n";
        let parsed = parse_sha256sums(text);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].sha, "abcdef");
        assert_eq!(parsed[0].path, "tools/libfrida-gadget.so");
        assert_eq!(parsed[1].path, "scripts/dump-all.js");
        assert!(is_sha256_hex(
            "5f582ac1aadbb2a79a4ab2c61b020344bef9ded7bd0faaa26b6a851b0273e5a2"
        ));
        assert!(!is_sha256_hex("xyz"));
    }

    #[test]
    fn dump_dir_naming() {
        assert_eq!(
            dump_dir_name("com.example.game", "20261205-120000"),
            "com.example.game-20261205-120000"
        );
        assert!(is_dump_dir_for(
            "com.example.game-20261205",
            "com.example.game"
        ));
        assert!(!is_dump_dir_for(
            "com.example.other-20261205",
            "com.example.game"
        ));
    }

    #[test]
    fn manifest_serializes_camel_case() {
        let manifest = DumpManifest {
            package_name: "com.example.game".to_string(),
            version_name: "1.0".to_string(),
            version_code: 7,
            target_sdk: 35,
            debuggable: false,
            created_at: 0,
            duration_ms: 3,
            dex_count: 1,
            lib_count: 1,
            lua_like_asset_count: 0,
            native_bytes: 0,
            total_bytes: 10,
            fingerprint: fingerprint_entries(&[entry("classes.dex")]),
            errors: vec![],
        };
        let json = serde_json::to_string(&manifest).unwrap();
        assert!(json.contains("\"packageName\""), "{json}");
        assert!(json.contains("\"engineGuess\":\"java\""), "{json}");
        assert!(!json.contains("package_name"), "{json}");
    }
}
