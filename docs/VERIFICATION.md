# ChatTransit 1.3.1 · Release verification

This report accompanies the original 1.3.1 source archive. It records the checks performed for that build.

## Rename checks

The source archive of Ponte 1.3.0 was verified against SHA-256 ae1db9e951662628443f59e32f40ace799a8a04e41edd2f516e3790775136ef2 and rebuilt separately. Each of its eight original fixture files produced byte-identical JSON through the old and new CLIs. The new Markdown signature and the historical signature were compared with both LF and CRLF, preserving the original line endings. Both extracted Linux executables reported ChatTransit 1.3.1. The historical name remains in the compatibility reader and regression test.

## Can a conversation continue?

Yes, with the active branch selected. A synthetic ChatGPT conversation contained one user message and two alternative assistant replies. Both import paths opened on RED. Moving to BLUE showed the other text. Refreshing before sending restored RED on both paths. **Check the last visible reply after reloading, then select the desired branch again.** Reload persistence is a limitation of this tested workflow.

Each run used a fresh temporary SQLite database, Open WebUI 0.14.3 on 127.0.0.1:18431, headless Firefox ESR 153.5.1, geckodriver 0.36.0 and Selenium 4.55.0. Settings → Data Controls received a real file through the page's chat-import-input file control. Selenium selected the file directly. The desktop file dialog was outside the test.

| Run | File supplied through Firefox | Observed result |
|---|---|---|
| A | branches.json, synthetic official-format ChatGPT array | 1 chat, active a, siblings a and b under u |
| B | Same file converted with ChatTransit | 1 chat, active a, siblings a and b under u |
| C | Combined demo.zip, roles.md and sample.jsonl | 5 chats with matching titles, including Caffè 🌙 and Tè 🌙 |

The test inspected the stored graph and the visible reply. After reselecting BLUE and sending a unique prompt, it returned to RED and sent another. A deterministic OpenAI-compatible endpoint on 127.0.0.1:18432/v1 received these complete message contents in order and returned STUB_OK.

~~~text
A  Ciao | BRANCH_BLUE | QA_A_BLUE
A  Ciao | BRANCH_RED  | QA_A_RED
B  Ciao | BRANCH_BLUE | QA_B_BLUE
B  Ciao | BRANCH_RED  | QA_B_RED
~~~

The harness matched one primary request per exact final prompt, checked the full sequence and excluded two auxiliary requests per run. No sibling text leaked into any of the four contexts. This proves route selection for this fixture. Model quality, context truncation on long chats and any private installation remain untested. C measured import only.

Native import worked equally well on A. ChatTransit adds local validation, diagnostics and batching across formats. See the upstream [file handler](https://github.com/open-webui/open-webui/blob/v0.14.3/src/lib/components/chat/Settings/DataControls.svelte) and [conversion utilities](https://github.com/open-webui/open-webui/blob/v0.14.3/src/lib/utils/index.ts).

## Independent checks

- Open WebUI API and temporary SQLite via FastAPI TestClient returned eight chats with matching supplied titles, dates, message contents, roles, timestamps, links and current nodes. Coverage includes Unicode and 256 messages sharing a timestamp. Open WebUI filled six missing message timestamps with the same time during import. A second import produced eight distinct new IDs. Updating a to b and reading back preserved both children. Repeated imports can create duplicates.
- Debian 13 x86_64, Rust 1.101.0. All 5 unit and 16 integration tests passed on native Linux and both release musl targets. ARM64 executed under QEMU. Tests include 80 generated trees and 80 broken variants, truncation, limits, unsafe ZIP paths, duplicate keys, overwrite protection and eight simultaneous writers with one successful save.
- Twelve PTY runs across both architectures and languages at 72×17, 40×11 and 30×8 checked selection, hidden content, preview, cancellation, saving, errors, small-screen fallback and restoration of terminal settings. No physical ARM hardware, Fedora KDE or Konsole session was available.
- Formatting and release Clippy with warnings denied passed. actionlint 1.7.9 passed locally. Hosted GitHub Actions was not run.
- Six RustSec findings on zip 2.6.1 led to a locked upgrade to 9.10.1. cargo-audit 0.23.0 scanned 69 locked dependencies against 1,691 advisories at [database revision bc59f0e](https://github.com/RustSec/advisory-db/tree/bc59f0e1a3b483937cc168f612e1fee83e0216ec) with no reported findings. Recheck at release time. Packaging compares declared license expressions to tools/reviewed.json and collects upstream notices. This is no legal clearance.
- Both stripped static ELF executables matched byte for byte across separate target directories on this host. Cross-host reproducibility remains untested. See the [release guide](RELEASE.md) for packaging and checksum verification.

## Follow-up checks for branch review

These checks were run separately from the original build using Open WebUI 0.14.3, Firefox 153.9.0esr and a local model stub. Only synthetic chats were used.

- Direct import (A) and converted import (B) sent the greeting, the selected RED or BLUE reply and the new prompt. The unselected sibling was absent.
- Mixed import (C) retained all five expected titles.
- Nested import (D) added a previous question and answer, plus a separate alternative to that first answer. Both sends preserved the earlier exchange followed by the greeting, the chosen reply and the new prompt. The alternative first answer and the other sibling were absent.
- Reloading after switching from RED to BLUE restored RED in A, B and D. The test reselected BLUE before sending, then selected RED and sent again.
- The API round trip checked eight imports including model fields, repeated import and switching to the other sibling.

## Guided terminal checks

The current [terminal capture](assets/terminal.txt) shows the development interface after 1.1.0. The PTY test covers the wide layout at 110×30 and 80×24, compact review at 72×17, diagnostics at 40×11, monochrome navigation at 35×9 and the resize prompt at 30×8. It checks that no files appear on startup, pasted paths require confirmation and previewing an alternative leaves the saved path unchanged. It covers hidden entries, quit confirmation, immediate cancellation, folder selection and renaming. The harness sends file URIs and typed paths through a pseudo-terminal. It does not exercise a desktop file manager or an emulator’s drop menu.

## Reproduce optional integration tests

Use a disposable environment with Python 3.12, Open WebUI 0.14.3 (CPU dependencies), Selenium 4.55.0, pyte 0.8.2, Firefox ESR and geckodriver. These are test-only dependencies. Use an isolated machine without private settings, leave both ports free and run from the extracted source root. The harness disables authentication on loopback. Use only synthetic data and avoid publishing raw server logs.

~~~bash
set -e
bin="$PWD/target/x86_64-unknown-linux-musl/release/ctransit"
export FIREFOX="$(command -v firefox-esr)"
export GECKODRIVER="$(command -v geckodriver)"
python tools/pty_test.py "$bin"
for run in A B C D; do python tools/browser.py "$run" "$bin"; done
tmp=$(mktemp -d)
"$bin" -o "$tmp/import.json" fixtures/demo.zip fixtures/generic.json fixtures/roles.md fixtures/chat.md fixtures/equal.json fixtures/sample.jsonl
python tools/verify_webui.py "$tmp/import.json"
~~~
