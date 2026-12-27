# Contributing to ChatTransit

## From fork to pull request

1. Fork [ChatTransit](https://github.com/T-i-a-7/ChatTransit) and clone your fork.
2. Start a branch from the latest `main`. Keep it focused on one change so reviewers can follow the reasoning.
3. Make the change and run the relevant checks below. Add a regression test for a bug fix.
4. Push your branch to your fork and open a pull request against `T-i-a-7/ChatTransit:main`.

## Write for the reviewer

Give your pull request a short, descriptive title. Write the description in plain language, as if you were explaining the change to a teammate. Explain what you noticed, why it matters and what someone will see after the change. Mention how you tested it and any limits you found. A few sentences are usually enough.

For example, a description for a file picker fix might read like this.

> When I reopened the file picker, it jumped back to the first file. That made it easy to lose my place in a long list. The picker now returns to the last selected file. I checked this with a folder containing 30 synthetic exports and added a test for reopening an empty folder.

## Check your change

For Rust changes, run these commands from the repository root.

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

For terminal changes, build the release binary and run the terminal checks with pyte installed.

```bash
cargo build --release --locked
python3 tools/pty_test.py target/release/chattransit
```

For a new input format, add an adapter in `src/formats.rs`, validate its fields and test both accepted and rejected examples. Document any lost information in [the format guide](docs/FORMATS.md).

## Protect private conversations

Use synthetic data in tests, screenshots and bug reports. Never attach personal exports, credentials or raw service logs. When reporting a conversion problem, include the input format, the step that failed and a minimal example that reproduces it.

Keep screenshots in `docs/screenshots/`. Replace the matching placeholder and update the README and the archive file list in `tools/package.sh` if the filename changes.
