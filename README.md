# Quick Capture

**Get a thought into Obsidian in two seconds, from anywhere on Windows.**

Press **Ctrl+Alt+N**, type, press **Ctrl+Enter**: the text is in your vault. No switching windows, no hunting for today's note.

![The Capture Window](docs/images/capture-window.png)

**[⬇ Download the latest version](https://github.com/krueger-hash/obsidian-quick-capture/releases/latest)** (Windows 10/11, free, MIT license)

---

## Why

Opening Obsidian, finding the right note and scrolling to the bottom takes long enough that small thoughts get lost. Quick Capture sits in your tray and gives you a small window that's always one shortcut away. You type, you send, you're back to what you were doing.

- **Works from anywhere.** A global shortcut, even when Obsidian is closed.
- **Several destinations.** Press **Tab** to switch between them, e.g. your journal, a project log or today's daily note.
- **Respects your vault.** It writes plain Markdown files using your own templates, so Obsidian picks up the changes right away.
- **Stays out of the way.** No title bar, no clutter, just a text box.

## Getting started

1. **Download** `Quick.Capture_x.y.z_x64-setup.exe` from the [latest release](https://github.com/krueger-hash/obsidian-quick-capture/releases/latest) and run it. It installs for your user only; no admin rights needed.
   > Windows may show **"Windows protected your PC"** because the installer isn't code-signed. Click **More info → Run anyway**. This only happens once.
2. **Set it up.** On first launch a short setup asks for:
   - your vault (pre-filled with the one Obsidian has open)
   - your shortcut
   - where Captures should go. A **Journal** destination is ready to use, and the setup can create a journal template for you.
3. **Capture.** Press **Ctrl+Alt+N** anywhere.

Quick Capture lives in the system tray. Left-click the tray icon to open the Capture Window; right-click it for **Settings** and **Quit**.

## Using the Capture Window

| Key | What it does |
| --- | --- |
| **Ctrl+Enter** | Send and close |
| **Enter** / **Shift+Enter** | New line |
| **Tab** / **Shift+Tab** | Next / previous destination |
| **Esc** | Cancel and discard the text |

The grey line under the buttons always shows where your text will land:

- `→ 2026-11-27 1912.md (new)`: a new note will be created.
- `→ Daily/2026-11-27.md`: the text will be added to the end of this note.
- `→ Daily/2026-11-27.md (will be created)`: today's note doesn't exist yet, so it will be created first.
- In amber: several notes fit, and the newest one is used. Hover to see them all.

If something goes wrong (say the vault folder is missing), the window stays open with your text and shows the error, so nothing gets lost.

The window stays on top and you can drag it anywhere by its top edge; it remembers where you put it.

## Destinations ("Targets")

![Targets in Settings](docs/images/settings-targets.png)

Set up as many destinations as you like under **Settings → Targets**. Their order is the order **Tab** cycles through, and the ⭐ marks the one selected when the window opens. Each Target works in one of two ways:

**New note: every Capture becomes its own note.**
Choose a folder and a file name pattern such as `{{date:YYYY-MM-DD HHmm}}`. If that name already exists, ` 2`, ` 3` and so on is added.

**Append: add the Capture to the end of an existing note.**
Quick Capture finds the right note in one of two ways:
- **By path**, e.g. `Daily/{{date}}.md`, which is today's daily note.
- **By properties**, e.g. "a note in `Journal/` whose `created` is today and whose `tags` contain `journal`". If several notes match, the most recently edited one wins.

If no note matches, it's created, from your template if you set one. You can also put a prefix in front of every Capture, such as `- ` for bullets or `- [ ] ` for tasks.

Every Target can use a different vault if you work with more than one.

### Templates and placeholders

When a note is created, Quick Capture can start from one of your template files. It understands the same placeholders as Obsidian's core Templates plugin, plus one of its own:

| Placeholder | Becomes |
| --- | --- |
| `{{date}}` | `2026-11-27` |
| `{{time}}` | `19:12` |
| `{{date:dddd, D MMMM}}` | `Friday, 27 November`, with any [Moment.js-style format](https://momentjs.com/docs/#/displaying/format/) |
| `{{title}}` | the new note's name |
| `{{capture}}` | **your text**. If the template has no `{{capture}}`, your text goes at the end. |

Example journal template:

```markdown
---
created: "{{date}}"
tags:
  - journal
---
{{capture}}
```

## Settings

**Settings** (tray icon → right-click) lets you change:

- the shortcut: click the field and press your new keys
- your default vault
- whether Quick Capture starts with Windows (on by default)
- whether the Capture Window stays on top (on by default)
- your Targets
- update checks

Everything is stored in a readable file, `%APPDATA%\Quick Capture\settings.toml`. You can edit it by hand too; changes are picked up as soon as you save.

## Updates

Quick Capture checks for new versions when it starts and once a day. When one is available you get a notification and can install it from **Settings** with one click. It never updates without asking. You can turn the checks off in Settings.

## FAQ

**Does Obsidian need to be running?** No. Quick Capture writes Markdown files directly into the vault folder. If Obsidian is open, the changes show up immediately.

**Does it work with synced vaults (OneDrive, Obsidian Sync, Git…)?** Yes. It only adds and appends to files; it never rewrites existing content.

**Can I use Templater templates?** Quick Capture fills in the core placeholders listed above. Templater's `<% %>` code is left as is.

**macOS / Linux?** Windows only for now.

**How do I uninstall it?** Windows Settings → Apps → Quick Capture. Your settings stay in `%APPDATA%\Quick Capture` until you delete that folder.

## Contributing

Bug reports and ideas are welcome in [Issues](https://github.com/krueger-hash/obsidian-quick-capture/issues). To build it yourself, see [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## License

[MIT](LICENSE)
