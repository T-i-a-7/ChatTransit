# Release candidate guide

ChatTransit uses [AGPL-3.0-only](../LICENSE). Review third-party notices and run the local checks below. When publishing binaries, provide the corresponding source from the same commit, including build scripts and required dependency sources, alongside the downloads. Signing and publication are manual.

## What happens when you release

| Who | Action | Result |
| --- | --- | --- |
| You | Start **Prepare release draft** on `main`. | GitHub tests the selected commit. |
| GitHub Actions | Package the source and both Linux builds of `ctransit`. | An unpublished draft contains three archives and `SHA256SUMS`, a list of their digital fingerprints. |
| You | Download and review those four files. Run the signing script locally. | The script checks each fingerprint and signs the list with your private key. |
| You | Upload `SHA256SUMS.sig`, review the notes and click **Publish release**. | Users can install the new stable version. |
| Installer | Verify the signature with the public key embedded in `install.sh`, then compare the downloaded archive to its fingerprint. | Installation stops if either check fails. |

The [release public key](#release-signing) is already embedded in the installer. Keep the private key on your machine. Only the public key goes into the installer. A signature confirms that the key holder signed the list. Review the build before signing it.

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

## GitHub Actions

Linux CI runs on pull requests targeting `main` and pushes to `main`. It checks formatting, installer behavior and RustSec advisories. Two native Linux runners lint, test and package the x86_64 and ARM64 musl builds. They run the packaged executable against synthetic data and exercise three terminal sizes. The x86_64 job also packages the source. These jobs have read-only repository access.

### Prepare a draft

1. Check the release key fingerprint and merge the intended Cargo version into `main`. Use a new version for every release.
2. On GitHub, open **Actions → Prepare release draft → Run workflow**, select **main** and run it. The workflow reuses Linux CI on that commit. It only creates a draft after all checks pass and the three archive checksums match.
3. Open **Releases**. Check the draft version and commit. An existing tag, draft or release blocks another draft for that version. If an upload failed, inspect the partial draft before retrying.
4. In a clean local checkout of the exact commit shown in the draft, use an empty `dist/` directory. Download the three archives and `SHA256SUMS` from the draft. Inspect the archives, compare them to the intended build and complete the acceptance checks. A checksum alone cannot establish provenance.
5. Sign the downloaded manifest locally and upload only the resulting signature as a new asset. Enter your passphrase when OpenSSL prompts you. Substitute the draft tag for `vX.Y.Z`.

```sh
sh tools/sign-release.sh --draft
gh release upload vX.Y.Z dist/SHA256SUMS.sig
```

6. Verify the draft contains all five assets and points to the exact build commit. Replace the temporary notes, then publish manually as the latest stable release when ready. An unsigned draft is unusable by the installer.

Only the draft job has write permission. It downloads artifacts from the same run and never executes the packaged code. Signing happens on the maintainer's machine. No workflow publishes a release or needs a private signing key.

## Release signing

The signer defaults to `~/.config/chattransit/keys/release-private.pem`. To use another location, append the absolute file path to either signing command. Keep the encrypted private key and its backup outside the repository. Never upload them to GitHub.

The SHA-256 fingerprint of the public key in DER format is
`660e6ecff0af6b8fd812ebc02ea60c0d4533bbd2bf752f04b9889dd612b524b3`.
Compare it with the maintainer’s copy from an independent channel. To check the installer key locally, run

```sh
sed -n '/^-----BEGIN PUBLIC KEY-----$/,/^-----END PUBLIC KEY-----$/p' install.sh |
  openssl pkey -pubin -outform DER | sha256sum
```

For rotation, create a new encrypted P-256 key pair in a separate private directory. Review the new public PEM in `install.sh`, update the fingerprint and distribute the installer before signing with the new key.

### Signing local builds

For archives built locally with `tools/package.sh`, keep the individual `.sha256` files in `dist/` and run

```sh
sh tools/sign-release.sh
```

For version X.Y.Z the archives are `ctransit-X.Y.Z-linux-x86_64.tar.gz`, `ctransit-X.Y.Z-linux-aarch64.tar.gz` and `ctransit-X.Y.Z-src.tar.gz`. The signer checks the individual archives and verifies its signature against the installer key. Only after success, attach the three versioned archives, `SHA256SUMS` and `SHA256SUMS.sig` to the same GitHub release. Tag the exact build commit as `vX.Y.Z` matching Cargo.toml. Publish as latest stable only after every asset is present. Never replace a released version in place.

## Dependencies

tools/reviewed.json pins the package name, version and declared license for the two target dependency graphs. The packaging step checks each against Cargo metadata and includes upstream notice files. For changes, inspect the crate source, its terms, advisories and applicable notices before editing the inventory. SHA-256 detects damaged downloads. Unsigned checksums do not authenticate the publisher.

## Acceptance

Use the synthetic examples and the [verification notes](VERIFICATION.md) before handling real chats. Check every archive in an empty directory, including architecture, CLI, terminal and offline conversion. For Fedora KDE, verify both terminal sizes and continuation with a model available on the target instance. Do not publish real chats, browser profiles, environment files or raw service logs.
