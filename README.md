<h1 align="center">ChatTransit</h1>
<p align="center">Turn local conversation files into a single Open WebUI import.</p>
<p align="center">
  <a href="https://github.com/T-i-a-7/ChatTransit/releases/latest"><img src="https://img.shields.io/github/v/release/T-i-a-7/ChatTransit?label=Release&amp;color=87D3F8" alt="Latest stable release"></a>
  <a href="https://github.com/T-i-a-7/ChatTransit/actions/workflows/ci.yml"><img src="https://github.com/T-i-a-7/ChatTransit/actions/workflows/ci.yml/badge.svg?branch=main" alt="Linux CI on main"></a>
  <img src="https://img.shields.io/badge/Language-Rust-D67B52" alt="Rust">
  <img src="https://img.shields.io/badge/Linux-x86__64%20%7C%20ARM64-38B99C" alt="Linux x86_64 and ARM64">
</p>

## 📖 About

ChatTransit is a small Rust converter with a scriptable CLI and a keyboard interface in English. It reads local chat archives, checks message relationships and builds native Open WebUI JSON. Use it when you want to keep alternative answers, combine several files or review a conversion before importing.

## Install on Linux

On **x86_64** or **ARM64**, install the latest signed release for your account without sudo or Rust.

```sh
curl -fsSL https://raw.githubusercontent.com/T-i-a-7/ChatTransit/main/install.sh | sh
```

The installer verifies the release signature and archive checksum, then adds `ctransit` to `~/.local/bin`. Run `ctransit` to open the interface or `ctransit --help` for CLI examples.

[Inspect the installer](docs/INSTALLATION.md#optional-inspection) · [Update or uninstall](docs/INSTALLATION.md#update-and-uninstall) · [Build from source](docs/INSTALLATION.md#build-from-source) · [Roadmap](docs/ROADMAP)

## Input formats

**Supported inputs** include ChatGPT exports, AI Archive raw JSON, generic JSON, JSON Lines, Markdown, plain text and ZIP archives. [Input formats and limits](docs/FORMATS.md) explains how branches, roles and timestamps are handled.

> [!IMPORTANT]
> Keep the original export. Attachments are excluded and hidden messages may become visible. Review the JSON before sharing it with a server or model. Keep private files outside the repository or in the ignored `exports/` directory.

## 💬 Picking up a conversation

Open WebUI 0.14.3 can already import supported ChatGPT JSON directly. For a single official conversation, try the built-in importer first. ChatTransit is useful for mixed archives, offline validation, diagnostics and converting other formats.

Choose Settings → Data Controls → Import Chats. Open the chat, select a model available on your instance and use the arrows beside the answer to select a branch. Verify the last reply before sending. In the [Firefox tests](docs/VERIFICATION.md#follow-up-checks-for-branch-review), reloading before sending restored the original branch in both import paths. Reselect the desired answer after a reload. The next model receives the selected conversation history subject to the server's own context limits.

Import the file once. Repeating the import can create duplicate chats. Open WebUI may assign an import timestamp to messages without one.

## Screenshots

| Select conversation files | Review chats and branches |
| --- | --- |
| ![File selection screenshot coming soon](docs/screenshots/files.svg) | ![Conversation review screenshot coming soon](docs/screenshots/review.svg) |

## Keyboard interface

Run `ctransit` in a terminal to start a new conversion. The interface is in English. Conversation text stays in its original language.

> The guided home screen requires ChatTransit 1.1.0 or later. If you have 1.0.0, [update the installation](docs/INSTALLATION.md#update-and-uninstall) to follow these steps.

1. **Import.** Press **Enter** to browse exports or **p** to enter a path. You can also paste one path directly on the home screen in terminals that support bracketed paste. The browser only opens when you request it.
2. **Review.** Press **Enter** on a file to review it with any files already marked. To combine several exports, mark each with **Space** and press **v**. Check the conversation list before saving.
3. **Save.** Press **Enter** to edit the destination. Press **Enter** again to write a new JSON file for Open WebUI. Existing files are never replaced.

| Key | Action |
|---|---|
| ↑ ↓, Home, End, PgUp, PgDn | Move through the current list |
| Enter, ← in the browser | Open a directory or review a file, go up one directory |
| Space, v | Mark or unmark a file, review marked files |
| c, Delete | Inspect the selection, remove an item |
| m | Toggle automatic or text-only input |
| a, p in review | Read diagnostic notes or preview the selected chat |
| ← →, ↑ ↓ in preview | Compare paths or move between turns |
| PgUp, PgDn in preview | Scroll the current turn |
| Ctrl+U | Clear the input or output path |
| Esc, q, Ctrl+C | Go back, quit outside the editor, or cancel |

Use `ctransit --simple` for a line-based menu. The CLI remains available without an interactive terminal.

Review shows the total number of chats, messages across all paths and chats with branches. Press **a** to see possible duplicate pairs by chat number. All copies stay in the export.

Preview opens on the active path. Each turn shows up to 4,096 characters. **Preview only** marks an alternative path. Comparing paths leaves the exported selection unchanged. Press **p** or **Esc** to return to review.

File names and conversation titles are visible. Message bodies stay hidden until you press p. The minimum size is 35 columns by 9 rows. Resize the terminal or press Esc if the screen is too small. Use NO_COLOR=1 for plain text.

[View a sample terminal session](docs/assets/terminal.txt) with synthetic chats.

## CLI examples

These examples use the synthetic files in the repository or a release archive. For a source build, replace `ctransit` with `./target/release/ctransit`.

```bash
ctransit --check fixtures/demo.zip
ctransit -o result.json fixtures/raw.json fixtures/generic.json fixtures/roles.md
ctransit --md -o text.json fixtures/chat.md
```

Run `ctransit --help` for examples. Use one action at a time. Put `--md` before `--check` or `-o` for text-only imports. Prefix filenames starting with a dash with `./`.

Exit status 1 indicates failure. A failed conversion leaves the destination untouched. Existing files are never replaced. Use a new filename on each run. Output is created with mode 0600. Keep original archives separately.

## Rust library

Use `convert_files` to get the chats and their diagnostics. Serialize only `report.chats` for Open WebUI.

```rust
use chattransit::convert_files;

fn main() -> anyhow::Result<()> {
    let report = convert_files(&["fixtures/demo.zip".into()], false)?;
    for note in &report.warnings {
        eprintln!("{note}");
    }
    serde_json::to_writer(std::io::stdout(), &report.chats)?;
    Ok(())
}
```

Use `batch(paths, text_only)` for JSON values alone. If upgrading, remove the language argument from `convert_files` and `convert_bytes`.

## Development

On Fedora, install the native build tools with `sudo dnf install cargo gcc`. Run the following checks locally.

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

See the [contribution guide](CONTRIBUTING.md), [release instructions](docs/RELEASE.md) and [verification notes](docs/VERIFICATION.md).
