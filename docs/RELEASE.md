# Release candidate guide

ChatTransit uses [AGPL-3.0-only](../LICENSE). Review third-party notices and run the local checks below. When publishing binaries, provide the corresponding source from the same commit, including build scripts and required dependency sources, alongside the downloads. Signing and publication are manual.

## Build

Use Rust 1.101.0 with rustfmt, Clippy and the x86_64 and aarch64 unknown-linux-musl targets, Python 3.12+, GNU tar and gzip. Run the commands from the root of a clean checkout or extracted source archive. Cargo.lock pins dependencies. The packaging script uses the bundled rust-lld, a fixed archive timestamp, sorted paths, normalized ownership and remapped build paths. Archives are written to dist/. Re-running replaces generated files there.

```bash
rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl
cargo fetch --locked
cargo fmt --check
cargo test --locked
python3 tests/installer.py
cargo install cargo-audit --version 0.23.0 --locked
cargo audit
tools/package.sh x86_64
tools/package.sh aarch64
tools/package.sh src
(cd dist && sha256sum -c *.sha256)
```

Each packaging run checks the staged files before creating the archive and verifies the resulting checksum. In a Git checkout, the source package must match the Git index. Binary packages include the LICENSE, README, docs and synthetic fixtures alongside the executable and notices. Review new files before staging them and updating the copy list. An extracted source tree lacks the Git index, so run the completeness check in the checkout first.

GitHub Actions is inactive. The original Linux workflow is preserved in `tools/check.yml.disabled` for future use.

## Release signing

Before the first release, create a dedicated signing key outside the checkout. Keep the private key encrypted and backed up. For example, in a private directory on the signing machine run the following commands once with unused filenames.

```sh
umask 077
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:prime256v1 -aes-256-cbc -out release-private.pem
openssl pkey -in release-private.pem -pubout -out release-public.pem
```

Replace the single `RELEASE_PUBLIC_KEY_PENDING` line in `install.sh` with the complete public PEM including its delimiters. Review and commit the public key before building. Never put the private key in the repository or release. Communicate its public fingerprint through an independent channel. For rotation, distribute the newly reviewed installer before switching keys.

From the checkout containing the pinned public key, build all three archives above and run the signer with an absolute path.

```sh
sh tools/sign-release.sh /absolute/path/to/release-private.pem
```

The signer checks the individual archives and verifies its signature against the installer key. Only after success, attach the three versioned archives, `SHA256SUMS` and `SHA256SUMS.sig` to the same GitHub release. Tag the exact build commit as `vX.Y.Z` matching Cargo.toml. Publish as latest stable only after every asset is present. Never replace a released version in place.

## Dependencies

tools/reviewed.json pins the package name, version and declared license for the two target dependency graphs. The packaging step checks each against Cargo metadata and includes upstream notice files. For changes, inspect the crate source, its terms, advisories and applicable notices before editing the inventory. SHA-256 detects damaged downloads. Unsigned checksums do not authenticate the publisher.

## Acceptance

Use the synthetic examples and the [verification notes](VERIFICATION.md) before handling real chats. Check every archive in an empty directory, including architecture, CLI, terminal and offline conversion. For Fedora KDE, verify both terminal sizes and continuation with a model available on the target instance. Do not publish real chats, browser profiles, environment files or raw service logs.
