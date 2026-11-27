# Quick Capture

A background app for Windows. A global hotkey opens a small window where you type a thought and send it straight into an Obsidian vault.

## Language

### Capturing

**Capture**:
The piece of text the user types and sends in one go.
_Avoid_: Quick note, entry, note (a "note" is a file in the vault)

**Capture Window**:
The small borderless window, opened by the Capture Hotkey, where a Capture is written and its Target is chosen.
_Avoid_: Popup, quick-add window, dialog

**Capture Hotkey**:
The system-wide key combination that opens the Capture Window.
_Avoid_: Shortcut, keybinding

**Send**:
Writing the current Capture to its Target and closing the Capture Window.
_Avoid_: Submit, save

**Onboarding**:
The one-time setup shown on first launch, where the user picks the default Vault and gets the "Journal" Target set up.
_Avoid_: Setup wizard, first-run

**Cancel**:
Closing the Capture Window and throwing away the current Capture.
_Avoid_: Close, dismiss

### Destinations

**Vault**:
An Obsidian vault: a folder of Markdown notes. The app has one default Vault, and a Target may override it.
_Avoid_: Notion vault, workspace

**Target**:
A named, user-configured destination for Captures, such as "Journal". It defines which Vault and note a Capture lands in and how it gets written there. The user cycles through Targets in the Capture Window.
_Avoid_: Template (that word means the file only), destination, profile

**Default Target**:
The Target the Capture Window has selected when it opens. Out of the box this is "Journal".

**Target Mode**:
How a Target writes a Capture. **New-note mode** creates a fresh note for every Capture. **Append mode** adds the Capture to the end of an existing Matching Note, creating that note first if it doesn't exist.

**Matching Note**:
The single existing note that an Append-mode Target identifies as the place for the current Capture, e.g. today's daily note.
_Avoid_: Current note, active note

**Match Rule**:
How an Append-mode Target finds its Matching Note. It is either a Path Pattern or a Property Rule.
_Avoid_: Identifier

**Path Pattern**:
A note path with placeholders, such as `Daily/{{date}}.md`. Filling in the placeholders gives exactly one path.

**Property Rule**:
A set of conditions on a note's frontmatter properties, such as "`created` is today and `tags` contains `journal`". A note that meets all of them counts as a match.

**Line Prefix**:
Optional text that an Append-mode Target puts in front of a Capture, such as `- ` or `- [ ] `.

**Template**:
A Markdown file in the Vault that is copied, with its placeholders filled in, when a Target creates a new note. It is never used for anything else.
_Avoid_: Target
