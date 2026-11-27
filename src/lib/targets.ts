// Helpers for editing Targets in the UI (Settings + Onboarding).
import type { MatchRule, Settings, Target, ValidationIssue } from "./types";
import { t } from "./i18n";

export const DEFAULT_NEW_NOTE_FILENAME = "{{date:YYYY-MM-DD HHmm}}";

export function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

export function uniqueTargetName(settings: Settings): string {
  const names = new Set(settings.targets.map((target) => target.name));
  for (let n = 1; ; n++) {
    const name = t.targets.newName(n);
    if (!names.has(name)) return name;
  }
}

export function newTarget(settings: Settings): Target {
  return {
    name: uniqueTargetName(settings),
    vault: "",
    template: "",
    mode: "new_note",
    folder: "",
    filename: DEFAULT_NEW_NOTE_FILENAME,
  };
}

/** Switches Target Mode, keeping name / Vault override / Template. */
export function withMode(target: Target, mode: Target["mode"]): Target {
  const base = { name: target.name, vault: target.vault ?? "", template: target.template ?? "" };
  if (mode === "new_note") return { ...base, mode, folder: "", filename: DEFAULT_NEW_NOTE_FILENAME };
  return { ...base, mode, line_prefix: "", match: { kind: "path", path: "" } };
}

export function matchRuleOfKind(kind: MatchRule["kind"]): MatchRule {
  if (kind === "path") return { kind, path: "" };
  return {
    kind,
    folder: "",
    include_subfolders: false,
    conditions: [{ property: "created", op: "equals", value: "{{date}}" }],
    create_at: "",
  };
}

/** UI shape: optional strings (Vault override, Template) become "" so inputs can bind. */
export function toUi(settings: Settings): Settings {
  const copy = clone(settings);
  for (const target of copy.targets) {
    target.vault ??= "";
    target.template ??= "";
  }
  return copy;
}

/** Backend shape: "" optional strings are dropped so serde sees `None`. */
export function normalizeSettings(settings: Settings): Settings {
  const copy = clone(settings);
  for (const target of copy.targets) {
    if (!target.vault || !target.vault.trim()) delete target.vault;
    if (!target.template || !target.template.trim()) delete target.template;
  }
  return copy;
}

export function hasErrors(issues: ValidationIssue[]): boolean {
  return issues.some((issue) => issue.severity === "error");
}

/** Issues of one Target whose field starts with one of `fields` (e.g. "match" matches "match.path"). */
export function issuesFor(issues: ValidationIssue[], target: string | null, ...fields: string[]): ValidationIssue[] {
  return issues.filter(
    (issue) =>
      issue.target === target &&
      fields.some((field) => issue.field === field || issue.field.startsWith(field + ".") || issue.field.startsWith(field + "[")),
  );
}
