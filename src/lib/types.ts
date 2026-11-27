// Mirrors of the qc-core serde types (crates/qc-core/src/settings.rs). Field names and tags
// match the TOML / JSON representation exactly.

export type ConditionOp = "equals" | "contains";

export interface PropertyCondition {
  property: string;
  op: ConditionOp;
  value: string;
}

export type MatchRule =
  | { kind: "path"; path: string }
  | {
      kind: "property";
      folder: string;
      include_subfolders: boolean;
      conditions: PropertyCondition[];
      create_at: string;
    };

interface TargetBase {
  name: string;
  /** Optional per-Target Vault override (absolute path). */
  vault?: string | null;
  /** Optional vault-relative Template path. */
  template?: string | null;
}

export type NewNoteTarget = TargetBase & { mode: "new_note"; folder: string; filename: string };
export type AppendTarget = TargetBase & { mode: "append"; line_prefix: string; match: MatchRule };
export type Target = NewNoteTarget | AppendTarget;

export interface Settings {
  vault: string;
  hotkey: string;
  autostart: boolean;
  always_on_top: boolean;
  check_updates: boolean;
  default_target: string;
  targets: Target[];
}

export type ValidationSeverity = "error" | "warning";

export interface ValidationIssue {
  severity: ValidationSeverity;
  target: string | null;
  field: string;
  message: string;
}

export interface CaptureTargets {
  targets: string[];
  defaultIndex: number;
}

export interface DestinationView {
  kind: "new_note" | "append" | "append_to_new";
  path: string;
  matches: string[];
}

export interface UpdateInfo {
  version: string;
  notes: string | null;
}

export interface SaveError {
  field: string | null;
  message: string;
}

export interface OnboardingDefaults {
  vault: string | null;
  hotkey: string;
}

export interface JournalTemplateInfo {
  existing: string | null;
  templatesFolder: string;
}
