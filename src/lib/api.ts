// Typed wrappers around the Rust commands (src-tauri/src/commands.rs).
import { invoke } from "@tauri-apps/api/core";
import type {
  CaptureTargets,
  DestinationView,
  JournalTemplateInfo,
  OnboardingDefaults,
  Settings,
  UpdateInfo,
  ValidationIssue,
} from "./types";

export const SETTINGS_CHANGED_EVENT = "settings-changed";
export const UPDATE_AVAILABLE_EVENT = "update-available";
export const CAPTURE_OPEN_EVENT = "capture-open";

export const api = {
  captureTargets: () => invoke<CaptureTargets>("capture_targets"),
  resolveDestination: (target: string) => invoke<DestinationView>("resolve_destination", { target }),
  sendCapture: (target: string, capture: string) => invoke<void>("send_capture", { target, capture }),
  hideCapture: () => invoke<void>("hide_capture"),

  getSettings: () => invoke<Settings | null>("get_settings"),
  validateSettings: (settings: Settings) => invoke<ValidationIssue[]>("validate_settings", { settings }),
  /** Rejects with a `SaveError`. */
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  /** `Settings::remove_target` semantics; rejects with the error text. */
  removeTarget: (settings: Settings, name: string) => invoke<Settings>("remove_target", { settings, name }),
  checkHotkey: (hotkey: string) => invoke<void>("check_hotkey", { hotkey }),
  pauseHotkey: () => invoke<void>("pause_hotkey"),
  resumeHotkey: () => invoke<void>("resume_hotkey"),
  appVersion: () => invoke<string>("app_version"),
  updateStatus: () => invoke<UpdateInfo | null>("update_status"),
  checkForUpdates: () => invoke<UpdateInfo | null>("check_for_updates"),
  installUpdate: () => invoke<void>("install_update"),

  onboardingDefaults: () => invoke<OnboardingDefaults>("onboarding_defaults"),
  journalTemplateInfo: (vault: string) => invoke<JournalTemplateInfo>("journal_template_info", { vault }),
  journalSettings: (vault: string, template: string | null) =>
    invoke<Settings>("journal_settings", { vault, template }),
  /** Rejects with a `SaveError`. */
  finishOnboarding: (settings: Settings, generateTemplateFor: string | null) =>
    invoke<void>("finish_onboarding", { settings, generateTemplateFor }),
};

/** Error text from a rejected invoke (commands reject with a string or a `SaveError`). */
export function errorText(err: unknown): string {
  if (typeof err === "string") return err;
  if (err && typeof err === "object" && "message" in err) return String((err as { message: unknown }).message);
  return String(err);
}
