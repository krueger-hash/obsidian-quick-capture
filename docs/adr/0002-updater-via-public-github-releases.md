# Updates come from public GitHub Releases, so the repo must stay public

The app updates itself with the Tauri updater, which reads releases and update metadata from the `krueger-hash/obsidian-quick-capture` GitHub repo. Releases are built and signed by a GitHub Actions workflow when a `v*` tag is pushed. The repo must stay **public**: the updater can't read releases from a private repo unless a GitHub token is built into the app, and we chose not to do that. Making the repo private silently breaks updates for every installed copy.

## Consequences

- Updates are signed with a Tauri updater key whose private half is stored as a repo secret. If that key is lost, installed copies can no longer verify updates and must be reinstalled by hand, so keep a backup of it.
- This is separate from Windows code signing, which we don't do yet (users see a one-time SmartScreen warning on first install).
- The repo was renamed from `quick-capture` to `obsidian-quick-capture` after v0.1.0. v0.1.0 installs still poll the old URL and rely on GitHub's rename redirect, so **never create a new repo named `krueger-hash/quick-capture`**.
