# Tauri 2 instead of a pure Rust GUI

The app is "built in Rust", but its windows are HTML/CSS running in WebView2 via Tauri 2. All logic lives in the Rust core: the global hotkey, tray, settings, Target resolution and vault writes. The deciding requirement was the Capture Window design: transparent, blurred, borderless, rounded, with a custom close button. That is easy in a WebView and hard to make look good in egui, iced or Slint, which also handle native text input (IME, selection, spellcheck) less well. We accept roughly 30–60 MB of RAM for WebView2 in exchange.

## Considered Options

- **egui / iced / Slint**: a single native binary with less memory use. Rejected because of the effort the design takes and the weaker text input.
