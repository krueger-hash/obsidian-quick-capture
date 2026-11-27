# Quick Capture

A tiny Windows tray app for getting thoughts into Obsidian fast. Press **Ctrl+Alt+N** anywhere, type, and press **Ctrl+Enter**: the text lands in your vault.

- **Targets**: switch between destinations with **Tab** right in the Capture Window, e.g. "Journal" (a new note for every Capture) or "Todo" (append to today's note).
- **New-note mode**: creates `<folder>/<filename pattern>.md` from an optional Template.
- **Append mode**: adds the Capture at the end of a Matching Note. The note is found by a Path Pattern (`Daily/{{date}}.md`) or a Property Rule (`created = {{date}}` and `tags contains journal`), and created from the Template if it's missing.
- Writes Markdown files directly, so Obsidian doesn't need to be running.

Vocabulary: [GLOSSARY.md](GLOSSARY.md). Design decisions: [docs/adr/](docs/adr/).

## Keys in the Capture Window

| Key | Action |
| --- | --- |
| Enter / Shift+Enter | New line |
| Ctrl+Enter | Send |
| Esc | Cancel (discard) |
| Tab / Shift+Tab | Next / previous Target |

## Settings

Settings are stored in `%APPDATA%\Quick Capture\settings.toml`. Edit them in the Settings window (tray icon → *Settings…*) or by hand; the app reloads the file on save. See the example in [`crates/qc-core/src/settings.rs`](crates/qc-core/src/settings.rs).

Template placeholders (Obsidian core syntax): `{{date}}`, `{{time}}`, `{{date:YYYY-MM-DD}}`, `{{time:HH:mm}}`, `{{title}}`, `{{capture}}`. Without `{{capture}}`, the Capture goes at the end of the new note.

## Install

Download the installer from [Releases](https://github.com/krueger-hash/quick-capture/releases/latest). It installs per user, without admin rights. The installer isn't code-signed, so the first time you run it Windows SmartScreen shows "Windows protected your PC": click *More info → Run anyway*. After that the app updates itself; it checks on launch and every 24 hours and asks before installing.

## Development

Requirements: Rust (stable), Node 22+, WebView2 (included in Windows 11).

```sh
npm install
npx tauri dev            # run the app
cargo test --workspace   # core tests (use the fixture vault in tests/fixtures/vault)
npx tauri build          # NSIS installer (needs TAURI_SIGNING_PRIVATE_KEY set)
```

Layout:

- `crates/qc-core/`: all logic (settings, Target resolution, Templates, vault writes), with no UI
- `src-tauri/`: the Tauri app (tray, hotkey, windows, updater)
- `src/`: the Svelte UI (Capture Window, Settings, Onboarding); UI text is in `src/lib/i18n/en.ts`

## Releasing

1. Bump the version in `src-tauri/tauri.conf.json`, `Cargo.toml` (`workspace.package`) and `package.json`.
2. Commit, then `git tag vX.Y.Z && git push --tags`.
3. GitHub Actions builds the installer, signs the update and publishes the release. The tag must match the version.

The updater signing key is stored in the repo secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. If the key is lost, installed copies can no longer update.

## License

MIT
