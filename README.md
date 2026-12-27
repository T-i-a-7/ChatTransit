![ChatTransit — offline chat conversion](docs/assets/banner.svg)

<h1 align="center">ChatTransit</h1>
<p align="center">Turn local conversation files into a single Open WebUI import.</p>
<p align="center">
  <img src="https://img.shields.io/badge/Version-1.3.1-87D3F8" alt="Version 1.3.1">
  <img src="https://img.shields.io/badge/Language-Rust-D67B52" alt="Rust">
  <img src="https://img.shields.io/badge/Linux-x86__64%20%7C%20ARM64-38B99C" alt="Linux x86_64 and ARM64">
</p>

## 📖 About

ChatTransit is a small Rust converter with a scriptable CLI and a keyboard interface in English or Italian. It reads local chat archives, checks message relationships and builds native Open WebUI JSON. Use it when you want to keep alternative answers, combine several files or review a conversion before importing.

## Browser extension · developer preview

[Install or build ChatTransit for Chromium and Firefox](docs/EXTENSION.md). Open a local ChatGPT export, compare alternate replies and keep all branches, selected paths or individual messages. Try the built-in example before opening a private archive.

The extension uses the browser context menu for text you select. It has no site or history permissions. For complete branches, import a ZIP or raw JSON. The shared Rust engine runs locally via WebAssembly.

## Quick start on Linux

With stable Rust, Cargo and a C linker installed, run these commands from the repository root. Cargo downloads dependencies on the first build.

```bash
cargo build --release --locked
./target/release/chattransit --check fixtures/demo.zip
./target/release/chattransit -o openwebui.json fixtures/demo.zip
```

The sample archive contains two synthetic chats. The first command after the build validates them without writing a file. The second creates `openwebui.json`. Choose a fresh output name for each run.

For the keyboard interface, run `./target/release/chattransit` or `./target/release/chattransit --lang it` for Italian.

**Supported inputs** include ChatGPT exports, AI Archive raw JSON, generic JSON, JSON Lines, Markdown, plain text and ZIP archives. [Input formats and limits](docs/FORMATS.md) explains how branches, roles and timestamps are handled.

> [!IMPORTANT]
> Keep the original export. Attachments are excluded and hidden messages may become visible. Review the JSON before sharing it with a server or model. Keep private files outside the repository or in the ignored `exports/` directory.

## 💬 Picking up a conversation

Open WebUI 0.14.3 can already import supported ChatGPT JSON directly. For a single official conversation, try the built-in importer first. ChatTransit is useful for mixed archives, offline validation, diagnostics and converting other formats.

Choose Settings → Data Controls → Import Chats. Open the chat, select a model available on your instance and use the arrows beside the answer to select a branch. Verify the last reply before sending. In the [1.3.1 Firefox test](docs/VERIFICATION.md), reloading before sending restored the original branch in both import paths. Reselect the desired answer after a reload. The next model receives the selected conversation history subject to the server's own context limits.

Import the file once. Repeating the import can create duplicate chats. Open WebUI may assign an import timestamp to messages without one.

## Using a Linux binary archive

If you have a prebuilt archive, open a terminal in its download folder. Check your architecture with `uname -m`. On ARM64 replace x86_64 with aarch64 below. Run directly without installing a runtime.

```bash
tar xzf chattransit-1.3.1-linux-x86_64.tar.gz
cd chattransit-1.3.1-linux-x86_64
./chattransit
```

Optional installation for your account, provided the command name is free.

```bash
mkdir -p "$HOME/.local/bin"
cp -i ./chattransit "$HOME/.local/bin/chattransit"
"$HOME/.local/bin/chattransit"
```

English is the default. Run `./chattransit --lang it` for Italian. Place the language flag first. Language changes the interface, leaving conversation text alone. The full-screen interface opens in an interactive terminal. Run from the folder containing your exports. Use **--simple** for path entry, pipes or a line-based menu. The CLI remains available without an interactive terminal.

| Key | Action |
|---|---|
| ↑ ↓, Home, End, PgUp, PgDn | Browse files, chats or notes |
| Enter or Space, ← | Open a directory or toggle a file, go up |
| c, Delete | Inspect the selection, remove an item |
| m | Toggle automatic or text-only input |
| v | Validate the selected files |
| a, p | Inspect diagnostic notes or toggle a short preview of the first message |
| Enter twice from review | Edit the destination, then confirm. Ctrl+U clears the field |
| Esc, q, Ctrl+C | Go back, quit outside the editor, or cancel |

File names and conversation titles are visible. Message bodies stay hidden until you press p. The minimum size is 35 columns by 9 rows. Resize the terminal or press Esc if the screen is too small. Use NO_COLOR=1 for plain text.

[View a sample terminal session](docs/assets/terminal.txt) with synthetic chats.

## CLI examples

These commands assume you extracted a binary archive. From a source checkout, replace `./chattransit` with `./target/release/chattransit`.

```bash
./chattransit --check fixtures/demo.zip
./chattransit -o result.json fixtures/raw.json fixtures/generic.json fixtures/roles.md
./chattransit --md -o text.json fixtures/chat.md
```

Exit status 1 indicates failure. A failed conversion leaves the destination untouched. Existing files are never replaced. Use a new filename on each run. Output is created with mode 0600. Keep original archives separately.

## 📂 Repository structure

```text
chattransit/
├── src/
│   ├── screen.rs     keyboard navigation and layout
│   ├── strict.rs     duplicate keys and structural limits
│   ├── main.rs       terminal menu, CLI and safe output
│   ├── lib.rs        batch API, limits and diagnostics
│   ├── archive.rs    file loading and ZIP selection
│   ├── document.rs   JSON Lines and format dispatch
│   ├── convert.rs    conversation tree and active branch
│   ├── model.rs      typed Open WebUI output
│   ├── i18n.rs       English and Italian messages
│   └── formats.rs    linear JSON and explicit transcripts
├── extension/        Svelte browser editor, manifests and tests
├── docs/             formats, verification and release guide
├── fixtures/         synthetic examples only
├── tests/            CLI and malformed input cases
└── tools/            packaging and integration checks
```

## Rust library

Use `convert_files` to choose a language per conversion. Each result owns its diagnostics. Serialize only `report.chats` for Open WebUI.

```rust
use chattransit::{convert_files, Language};

fn main() -> anyhow::Result<()> {
    let report = convert_files(&["fixtures/demo.zip".into()], false, Language::Italian)?;
    for note in &report.warnings {
        eprintln!("{note}");
    }
    serde_json::to_writer(std::io::stdout(), &report.chats)?;
    Ok(())
}
```

The two-argument `batch` function still returns JSON values in English mode. Replace calls to `set_italian`, `italian` and `warnings()` with an explicit language and the returned report. The former `tr!` and `both!` macros have been removed.

## Development

On Fedora, install the native build tools with `sudo dnf install cargo gcc`. Run the following checks before contributing.

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

For the static release with rustup, add the musl target and build with it.

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --locked --target x86_64-unknown-linux-musl
```

See the [release instructions](docs/RELEASE.md) and [verification notes](docs/VERIFICATION.md).

## 🤝 Contributions and feedback

Report the input format, failing step and a minimal synthetic example. Never attach personal exports. To support a new format, add an explicit adapter in formats.rs, validate its fields, document any information loss and test both successful and rejected examples.

## 📄 License

ChatTransit is licensed under the [GNU Affero General Public License, version 3 only](LICENSE) (`AGPL-3.0-only`).

Third-party dependencies retain their own licenses. See the [dependency inventory](docs/DEPENDENCIES.md) and the `licenses/` directory in binary archives.
