# Release candidate guide

ChatTransit uses [AGPL-3.0-only](../LICENSE). Review third-party notices and run the local checks below. When publishing binaries, provide the corresponding source from the same commit, including build scripts and required dependency sources, alongside the downloads. No publishing step or signing key is configured.

## Build

Use Rust 1.101.0 with rustfmt, Clippy and the x86_64 and aarch64 unknown-linux-musl targets, Python 3.12+, GNU tar and gzip. Run the commands from the root of a clean checkout or extracted source archive. Cargo.lock pins dependencies. The packaging script uses the bundled rust-lld, a fixed archive timestamp, sorted paths, normalized ownership and remapped build paths. Archives are written to dist/. Re-running replaces generated files there.

```bash
rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl
cargo fetch --locked
cargo fmt --check
cargo test --locked
cargo install cargo-audit --version 0.23.0 --locked
cargo audit
tools/package.sh x86_64
tools/package.sh aarch64
tools/package.sh src
(cd dist && sha256sum -c *.sha256)
```

Each packaging run checks the staged files before creating the archive and verifies the resulting checksum. In a Git checkout, the source package must match the Git index. Binary packages include the LICENSE, README, docs and synthetic fixtures alongside the executable and notices. Review new files before staging them and updating the copy list. An extracted source tree lacks the Git index, so run the completeness check in the checkout first.

GitHub Actions is inactive. The original Linux workflow is preserved in `tools/check.yml.disabled` for future use.

## Dependencies

tools/reviewed.json pins the package name, version and declared license for the two target dependency graphs. The packaging step checks each against Cargo metadata and includes upstream notice files. For changes, inspect the crate source, its terms, advisories and applicable notices before editing the inventory. SHA-256 detects damaged downloads. Unsigned checksums do not authenticate the publisher.

## Acceptance

Use the synthetic examples and the [verification notes](VERIFICATION.md) before handling real chats. Check every archive in an empty directory, including architecture, CLI, terminal and offline conversion. For Fedora KDE, verify both terminal sizes and continuation with a model available on the target instance. Do not publish real chats, browser profiles, environment files or raw service logs.
