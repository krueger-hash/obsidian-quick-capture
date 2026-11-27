# Development

Requirements: Rust (stable), Node 22+, WebView2 (included in Windows 11).

```sh
npm install
npx tauri dev                 # run the app with hot reload
cargo test --workspace        # core tests
npx tauri build --no-bundle   # optimized exe at target/release/quick-capture.exe
npx tauri build               # NSIS installer (needs TAURI_SIGNING_PRIVATE_KEY set)
```

To try the app without touching your real settings or vault, point `APPDATA` at a scratch folder and use a copy of the fixture vault:

```powershell
$test = "$env:TEMP\qc-test"
New-Item -ItemType Directory -Force "$test\appdata" | Out-Null
Copy-Item -Recurse -Force tests\fixtures\vault "$test\vault"
$env:APPDATA = "$test\appdata"
npx tauri dev
```

## Layout

- `crates/qc-core/`: all logic (settings, Target resolution, Templates, vault writes). It has no UI and is fully tested against the fixture vault in `tests/fixtures/vault/`.
- `src-tauri/`: the Tauri app (tray, global hotkey, windows, settings file watcher, updater).
- `src/`: the Svelte UI (Capture Window, Settings, Onboarding). UI text lives in `src/lib/i18n/en.ts`. Backend text lives in `src-tauri/src/strings.rs` and `crates/qc-core/src/error.rs`.

Vocabulary: [GLOSSARY.md](../GLOSSARY.md). Design decisions: [docs/adr/](adr/).

## Releasing

1. Bump the version in `src-tauri/tauri.conf.json`, `Cargo.toml` (`workspace.package`) and `package.json`.
2. Commit, then `git tag vX.Y.Z && git push --tags`.
3. GitHub Actions builds the installer, signs the update and publishes the release. The tag must match the version.

The updater signing key lives in the repo secret `TAURI_SIGNING_PRIVATE_KEY` (optionally `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). If it's lost, installed copies can no longer update. The repo must stay public for the updater to work; see [ADR 0002](adr/0002-updater-via-public-github-releases.md).
