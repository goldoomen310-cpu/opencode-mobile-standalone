# live-dump-rs

Rust core for the virtual live-dump sandbox: APK fingerprinting, native
maps range selection, capped IO planning, sandbox path guards, asset
checksum parsing, and the dump manifest schema.

The Android adapters (`modules/virtual-runtime` in Kotlin, and
`SandboxControl` in `standalone-runtime`) own only the framework calls
that Rust cannot make without a JNI bridge — `DexClassLoader`, package
manager queries, `ProcessBuilder`, `HttpURLConnection`, `/proc/self/mem`
reads — and mirror these semantics (shadow pair, like the other
rust-anything ports in this repo). The crate is `cdylib`-ready for a
future JNI bridge with no API changes.

## Functions

- `sanitize_package` / `is_valid_package` / `dump_dir_name` / `is_dump_dir_for`
  — dump naming, mirroring `LiveDumpEngine` / `SandboxControl`.
- `fingerprint_entries` — dex/lib/engine guess from zip entry names,
  mirroring `LiveDumpEngine.fingerprint` (sample-capped, same lib set).
- `parse_maps` — readable-range selection over `/proc/self/maps` text with a
  cumulative copy cap, mirroring `LiveDumpEngine.dumpNativeModules`.
- `CappedBuffer` / `clamp_read_cap` / `read_plan` — bounded drain/read
  planning mirroring `SandboxControl` (note: Rust caps bytes, the Kotlin
  drain caps chars per line).
- `resolve_inside` / `is_safe_zip_entry` — lexical traversal guards
  mirroring `SandboxControl.resolveInside` and the `AssetStore` zip-slip check.
- `parse_sha256sums` / `is_sha256_hex` — `SHA256SUMS` parsing mirroring
  `AssetStore.verifyStaging`.
- `DumpManifest` — `manifest.json` schema (camelCase, as written on device).

JS/wasm surface (JSON strings in/out): `fingerprintEntries`, `parseMaps`,
`resolveInside`, `parseSha256sums`.

## Loop

```sh
cargo test            # host unit tests (pure logic, no Android needed)
cargo clippy -- -D warnings
```

No rust-anything record/shadow harness is wired for this crate yet; the
Kotlin adapters are the live implementation and this crate is the tested
canonical logic they mirror. When the JNI bridge lands, swap the adapter
bodies for `extern "C"` calls into this same `port` module.
