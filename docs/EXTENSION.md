# ChatTransit browser extension

This developer preview runs the Rust converter in a local WebAssembly worker. The extension supports Chromium and Firefox, with English and Italian controls. The Linux executable is optional.

## Try it locally

1. Unzip the package for your browser into a directory you can keep. If building from source, use the generated directory directly.
2. **Chromium** — open `chrome://extensions`, enable Developer mode, click **Load unpacked** and select the directory containing `manifest.json`.
3. **Firefox** — open `about:debugging#/runtime/this-firefox`, click **Load Temporary Add-on** and select `manifest.json`. This unsigned installation lasts until Firefox restarts.
4. Open ChatTransit from the toolbar, open the workspace and choose **Explore an example with two replies**. Use **⇄** on each reply, then **Compare**. Choose **◎** to make a message the endpoint of the active path.
5. Choose **Open WebUI** and **All branches**. **Check & preview** shows the JSON before saving. Import it once in the destination and check the selected branch before continuing.

## Bring a conversation

- For a full tree, choose a [ChatGPT data export](https://help.openai.com/en/articles/7260999-how-do-i-export-my-chatgpt-history-and-data), a raw conversation JSON, an existing AI Archive ZIP or a [ChatTransit document](FORMATS.md). Branches must be present in the input. If the ZIP exceeds the size limit, extract the conversation JSON files locally and open them individually.
- For an excerpt, select text on a page and choose **Open selection in ChatTransit** from the context menu. Alternatively paste text into the workspace. An excerpt becomes a single user message. Check the selection for missing line breaks or truncation by the browser.
- One local file can contain many chats. Select a chat by title. Changing chats resets the current path selection. ZIP can export the whole input, using the current endpoint for the displayed chat and the imported endpoints for the others.
- The extension never reads a site's DOM, calls private ChatGPT endpoints or seeks out hidden replies. It cannot infer missing messages, speaker labels or branches from a plain selection.

## Choose the output

| Choice | What is saved |
|---|---|
| ChatTransit, JSONL | A versioned tree with short local IDs, as formatted JSON or one record on one line |
| Open WebUI | Import array with history, siblings and the chosen active path |
| HTML | Standalone document with an offline path selector. Requires JavaScript for navigation. Chat text is displayed literally |
| ZIP | Native JSON per chat or per terminal path. Splitting paths repeats shared ancestors |
| Markdown, Markdown v1 | One path as readable text or a signed transcript for reimport. Use JSON for exact whitespace and ambiguous speaker headings |
| TXT, PDF | One text path. Use the browser print dialog to save PDF |
| JEX | Experimental single Markdown note for Joplin. Validate in a disposable notebook before relying on it |
| Raw | The entire original file, byte for byte, regardless of the selected chat or filters. This may include private metadata and attachments |

**Standard** preserves available titles, timestamps and model hints. **Essential** removes those source fields. Open WebUI may require fallback names. Neither mode redacts personal information in messages. Normalized exports exclude attachments and may expose formerly hidden text. Read the import notes. The attachment-free export cannot replace the original backup.

Choosing individual messages makes each retained message with a missing parent a new root. If the active endpoint is excluded, the last included message becomes active. Choose **Selected paths** to include the ancestors of checked leaves. Text formats always follow the active path.

## Privacy and limits

The only declared permission is `contextMenus`. No host permissions, background page scanning, telemetry, browser history, clipboard reading or saved chats. A context-menu selection is held in memory for one handoff, with a 30-second timeout. If the background process stops, repeat the selection or paste it. Exported files, browser download records and print jobs remain under your control. Close the workspace when done.

Input limits follow [the Rust converter](FORMATS.md). The browser additionally limits processing to 60 seconds per worker and generated ZIP contents to 64 MiB before revalidation. Preview text is capped at 32,000 characters, except for printing. Large chats can require several copies in memory. Prefer the CLI for bulk work.

## Build and test

Use Bash, Python 3, Node 24 or 26, npm, stable Rust with rustup and the matching wasm-bindgen CLI. Run from the repository root.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
cd extension
npm ci --ignore-scripts
npm run build
npx playwright install chromium
node tests/browser.mjs
```

The build generates bindings in `extension/generated/`, checks Svelte and TypeScript, runs the WebAssembly tests, then creates `extension/dist/{chromium,firefox}/` and two ZIP files. Dependency installation needs network access. Runtime assets are bundled. The Chromium test uses an ephemeral profile and synthetic data. For Firefox, follow the temporary installation steps above.

Keep the extension ZIPs separate from CLI releases. Distribute corresponding source and notices alongside published builds. No signing, store publication or hosted CI is configured.
