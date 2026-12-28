# ChatTransit

## Maintainer decisions

- Start pull request descriptions with the user-visible change. Use short headings and bullets to make the scope and verification easy to scan.
- Use `ctransit` for the command and release archive prefix. Keep ChatTransit as the product name and preserve the Rust crate name and file format identifiers.
- Run read-only CI on pull requests into main and pushes to main. Release preparation is manual from main and must stop at an unpublished draft. Keep signing keys local and leave publication to the maintainer.
- Use Git history for changes. Do not recreate a standalone changelog.
- The maintainer chose `AGPL-3.0-only`. Keep the version fixed at 3 and include the full `LICENSE` in source and binary archives. The dependency inventory covers third-party code only.
- Design for the guided terminal interface first. Keep the CLI focused on quick checks and exports. Esc goes back or asks before quitting from home. Ctrl+C cancels immediately.

## Compatibility and privacy

- Ponte was the previous name. Keep reading `<!-- ponte:v1 -->` so old transcripts retain their turns. Use `<!-- chattransit:v1 -->` in new examples. Ordinary headings can be quoted conversation text and must never imply speaker changes on their own.
- Keep conversion offline. Use synthetic chats for fixtures, screenshots and reports. Keep private exports and the original handoff in ignored storage. Review each new fixture before adding it to the archive list in `tools/package.sh`.
- Keep the interface and diagnostics in English. Preserve the original language of conversation content. For terminal changes, run `tools/pty_test.py` with the release binary and pyte (see `docs/VERIFICATION.md`).

## Evidence for releases

- `docs/VERIFICATION.md` records the original 1.3.1 build. Distinguish those results from checks run on the current revision. The Open WebUI harness disables authentication. Use a disposable environment without personal data.
- For branch changes, verify which turns reach the model after selecting each sibling. In the recorded Open WebUI 0.14.3 test, reloading reset the selection. Reselect before sending and report reload behavior separately.
- For dependency changes, review notices for both Linux targets before updating `tools/reviewed.json`. Follow `docs/RELEASE.md` for packaging.
