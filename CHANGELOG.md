# Changelog

## 1.3.1 · ChatTransit

- Renamed Ponte to ChatTransit. The executable and Rust crate are now chattransit. Earlier Markdown headers remain supported.

## 1.3.0 · Linux release candidate

- Added English as default and --lang it for Italian, including CLI diagnostics and the simple menu. English fallback titles and placeholders apply to missing content.
- Updated zip from 2.6.1 to 9.10.1 after six RustSec findings. Explicitly reject absolute paths, drive prefixes and duplicate member names.
- Added deterministic tree generation, concurrency and locale tests. Added browser checks for native and converted imports, branch switching, reload and actual continuation against a local deterministic endpoint.
- Added static ARM64 packaging, QEMU verification, minimal-permission Linux CI, reviewed dependency inventory and reproducible archive settings.

## 1.2.0 · Release candidate

- Full-screen keyboard interface with compact mode, review, diagnostics, optional text reveal, output editing and a --simple fallback.
- Added .jsonl and .ndjson for independent conversation records, including ZIP members.
- Reject duplicate JSON keys, structural overload and oversized strings before building a full JSON tree. Added position-aware errors, per-file counts and explicit truncation notices.
- Added generated malformed inputs, PTY tests and real Open WebUI round trips covering repeated imports, duplicate dates and branch changes.
- Limits are stricter than 1.1.0. Split large inputs and fix duplicate keys before conversion.

## 1.1.0 · Release candidate

- Added mixed batches, generic JSON, official conversation shards, TXT and explicitly labelled Markdown. Ordinary Markdown remains a single transcript.
- Added a paginated file picker, review and retry flow, optional content preview, plain output and --check.
- Added validation for timestamps, graph structure, unknown generic fields, ZIP paths, member sizes and compression ratios. Existing files and symlink destinations are protected by no-clobber persistence.
- Added CLI regression tests and an optional isolated Open WebUI round-trip test.
- Changed automatic ZIP selection to prefer raw or official conversations over secondary JSON. Strict validation can reject previously accepted malformed files.

## 1.0.0 · Initial prototype

- Converted AI Archive JSON, ZIP and Markdown into Open WebUI history using a Rust CLI and interactive menu.
