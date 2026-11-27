// Turning a KeyboardEvent into an accelerator string the backend understands
// (global-hotkey syntax, e.g. "Ctrl+Alt+N", "Ctrl+Shift+Space", "Super+Alt+F5").

const MODIFIER_CODES = new Set([
  "ControlLeft",
  "ControlRight",
  "AltLeft",
  "AltRight",
  "ShiftLeft",
  "ShiftRight",
  "MetaLeft",
  "MetaRight",
  "OSLeft",
  "OSRight",
]);

export type RecordResult =
  | { kind: "pending" } // only modifiers so far
  | { kind: "needs-modifier" }
  | { kind: "ok"; accelerator: string };

function keyName(code: string): string | null {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code;
  if (/^Numpad/.test(code)) return code;
  const allowed = [
    "Space", "Enter", "Backspace", "Delete", "Insert", "Home", "End", "PageUp", "PageDown",
    "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Minus", "Equal", "Comma", "Period",
    "Slash", "Semicolon", "Quote", "BracketLeft", "BracketRight", "Backslash", "Backquote",
    "PrintScreen", "ScrollLock", "Pause",
  ];
  return allowed.includes(code) ? code : null;
}

export function recordHotkey(e: KeyboardEvent): RecordResult {
  if (MODIFIER_CODES.has(e.code)) return { kind: "pending" };
  const key = keyName(e.code);
  if (!key) return { kind: "pending" };
  const mods: string[] = [];
  if (e.ctrlKey) mods.push("Ctrl");
  if (e.altKey) mods.push("Alt");
  if (e.shiftKey) mods.push("Shift");
  if (e.metaKey) mods.push("Super");
  if (!e.ctrlKey && !e.altKey && !e.metaKey) return { kind: "needs-modifier" };
  return { kind: "ok", accelerator: [...mods, key].join("+") };
}

/** Human-friendly rendering of an accelerator ("Super" is the Windows key). */
export function displayHotkey(accelerator: string): string {
  return accelerator
    .split("+")
    .map((part) => (/^(super|cmd|command)$/i.test(part) ? "Win" : part))
    .join(" + ");
}
