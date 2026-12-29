<p align="center">
  <img src="docs/assets/banner.webp" width="100%" alt="A moving van carries conversations from the cloud to a local archive.">
</p>

<h1 align="center">ChatTransit</h1>
<p align="center">Turn local conversation files into a single Open WebUI import.</p>
<p align="center">
  <a href="https://github.com/T-i-a-7/ChatTransit/releases/latest"><img src="https://img.shields.io/github/v/release/T-i-a-7/ChatTransit?label=Release&amp;labelColor=13283D&amp;color=8BDFFF" alt="Latest stable release"></a>
  <a href="https://github.com/T-i-a-7/ChatTransit/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/T-i-a-7/ChatTransit/ci.yml?branch=main&amp;label=Linux%20CI&amp;labelColor=13283D" alt="Linux CI on main"></a>
  <img src="https://img.shields.io/badge/Language-Rust-FFB662?labelColor=13283D" alt="Rust">
  <img src="https://img.shields.io/badge/Linux-x86__64%20%7C%20ARM64-8BDFFF?labelColor=13283D" alt="Linux x86_64 and ARM64">
</p>

## 📖 About

Run `ctransit` to convert chats in a guided terminal interface. Everything runs locally. It reads local chat archives, checks message relationships and builds native Open WebUI JSON. Use it when you want to keep alternative answers, combine several files or review a conversion before importing.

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

## Convert your first chat

Open a terminal and run **`ctransit`**. The header shows your current step. The shortcuts at the bottom change as you go.

> The folder picker requires ChatTransit 1.2.0 or later. In 1.1.0, type the output path directly in Save or [update your installation](docs/INSTALLATION.md#update-and-uninstall).

1. **Choose files.** Press **Enter** to browse. Open a file with **Enter**, or mark several with **Space** and press **v**. Enter on a file includes everything already marked.
2. **Review chats.** Every conversation in the list and all its branches will be exported. Move with **↑ ↓** and press **p** to read the highlighted chat. Press **Enter** to choose where to save.
3. **Save as.** Edit the path or press **Tab** to browse folders. Open a folder with **Enter**, then press **Space** to use the current folder. Check the full destination at the bottom. Only **Enter** in the path editor writes the JSON file. Existing files are never replaced.

### Paste or drop a file

Press **p** on the home screen and drag one local file into the terminal, or paste its path. Check the path and press **Enter** to add it to **Selected files**. Press **v** to review. Terminals that send bracketed paste also support pasting directly on the home screen.

Drag and drop depends on the terminal. Choose the option that inserts the file path if your terminal offers a menu. Local `file://` URIs, quoted paths and backslash-escaped spaces are supported. If nothing appears, copy the path manually.

### Keyboard shortcuts

| Key | Action |
|---|---|
| ↑ ↓, Home, End, PgUp, PgDn | Move through the current list |
| Enter, ← in a folder | Open the highlighted item or go up one directory |
| h | Show or hide dotfiles and hidden directories. They start hidden. |
| Space, v in the file browser | Mark or unmark a file, review marked files |
| c, Delete | Open Selected files, remove a file from the list |
| m | Toggle automatic or text-only input |
| a, p in review | Read conversion details or preview the highlighted chat |
| ← →, ↑ ↓ in preview | Compare paths or move between turns |
| PgUp, PgDn in preview | Scroll the current turn |
| Tab, Ctrl+W in Save as | Choose a folder or clear just the filename |
| Ctrl+U | Clear the entire input or output path |
| Esc | Go back. On the home screen, ask before quitting. |
| q outside text fields | Ask before quitting. Press **y** to quit or **Esc** to stay. |
| Ctrl+C | Quit immediately without saving |

Review shows the total number of chats, messages across all paths and chats with branches. Press **a** to see possible duplicate pairs by chat number. All copies stay in the export.

Preview opens on the active path. Each turn shows up to 4,096 characters. **Preview only** marks an alternative path. Comparing paths leaves the exported selection unchanged. Press **p** or **Esc** to return to review.

File names and conversation titles are visible. Message bodies stay hidden until you press p. The minimum size is 35 columns by 9 rows. Resize the terminal or press Ctrl+C if the screen is too small. Use NO_COLOR=1 for plain text.

[View a sample terminal session](docs/assets/terminal.txt) with synthetic chats.

## Optional CLI commands

Use the CLI for quick checks, direct exports and scripts. Running without arguments requires an interactive terminal. ChatTransit 1.2.0 removes the line-based `--simple` menu. Run `ctransit` to open the guided interface.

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
