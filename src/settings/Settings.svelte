<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { api, errorText, SETTINGS_CHANGED_EVENT, UPDATE_AVAILABLE_EVENT } from "../lib/api";
  import { t } from "../lib/i18n";
  import { clone, hasErrors, issuesFor, normalizeSettings, toUi } from "../lib/targets";
  import type { SaveError, Settings, UpdateInfo, ValidationIssue } from "../lib/types";
  import FolderField from "../lib/components/FolderField.svelte";
  import HotkeyField from "../lib/components/HotkeyField.svelte";
  import Issues from "../lib/components/Issues.svelte";
  import TargetEditor from "../lib/components/TargetEditor.svelte";
  import Toggle from "../lib/components/Toggle.svelte";

  type Tab = "general" | "targets";

  let tab = $state<Tab>("general");
  let saved = $state<Settings | null>(null);
  let draft = $state<Settings | null>(null);
  let issues = $state<ValidationIssue[]>([]);
  let selectedTarget = $state(0);

  let hotkeyError = $state("");
  let saveError = $state("");
  let saving = $state(false);
  let justSaved = $state(false);

  let version = $state("");
  let update = $state<UpdateInfo | null>(null);
  let updateMessage = $state("");
  let checking = $state(false);
  let installing = $state(false);

  const draftJson = $derived(draft ? JSON.stringify(normalizeSettings(draft)) : "");
  const savedJson = $derived(saved ? JSON.stringify(normalizeSettings(saved)) : "");
  const dirty = $derived(draftJson !== savedJson);
  const blocked = $derived(hasErrors(issues));
  const generalIssues = $derived(issues.filter((i) => i.target === null && i.field !== "vault" && i.field !== "hotkey"));
  const targetIssueCount = $derived(issues.filter((i) => i.target !== null && i.severity === "error").length);

  async function load() {
    const settings = await api.getSettings();
    if (!settings) return;
    saved = toUi(settings);
    draft = toUi(settings);
    selectedTarget = Math.min(selectedTarget, draft.targets.length - 1);
  }

  // Validate the draft whenever it changes (debounced).
  let validateTimer: ReturnType<typeof setTimeout> | undefined;
  let validateSeq = 0;
  $effect(() => {
    const json = draftJson;
    if (!json) return;
    clearTimeout(validateTimer);
    validateTimer = setTimeout(async () => {
      const seq = ++validateSeq;
      try {
        const result = await api.validateSettings(JSON.parse(json) as Settings);
        if (seq === validateSeq) issues = result;
      } catch (err) {
        if (seq === validateSeq) saveError = errorText(err);
      }
    }, 150);
  });

  $effect(() => {
    if (dirty) justSaved = false;
  });

  async function save() {
    if (!draft || blocked || saving) return;
    saving = true;
    saveError = "";
    try {
      await api.saveSettings(normalizeSettings(draft));
      saved = clone(draft);
      hotkeyError = "";
      justSaved = true;
    } catch (err) {
      const e = err as SaveError;
      if (e && typeof e === "object" && e.field === "hotkey") {
        hotkeyError = e.message;
        tab = "general";
      } else {
        saveError = errorText(err);
      }
    } finally {
      saving = false;
    }
  }

  function discard() {
    if (saved) draft = clone(saved);
    hotkeyError = "";
    saveError = "";
  }

  async function checkNow() {
    checking = true;
    updateMessage = "";
    try {
      const found = await api.checkForUpdates();
      update = found;
      if (!found) updateMessage = t.settings.upToDate(version);
    } catch (err) {
      updateMessage = t.settings.checkFailed(errorText(err));
    } finally {
      checking = false;
    }
  }

  async function install() {
    installing = true;
    updateMessage = "";
    try {
      await api.installUpdate();
    } catch (err) {
      updateMessage = t.settings.checkFailed(errorText(err));
      installing = false;
    }
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "s" && e.ctrlKey) {
      e.preventDefault();
      save();
    }
  }

  onMount(() => {
    load();
    api.appVersion().then((v) => (version = v));
    api.updateStatus().then((u) => (update = u));
    const unlisten = [
      listen(SETTINGS_CHANGED_EVENT, async () => {
        const settings = await api.getSettings();
        if (!settings) return;
        const wasDirty = dirty;
        saved = toUi(settings);
        if (!wasDirty) draft = toUi(settings);
      }),
      listen<UpdateInfo>(UPDATE_AVAILABLE_EVENT, (event) => (update = event.payload)),
    ];
    return () => unlisten.forEach((p) => p.then((fn) => fn()));
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div class="layout">
  <nav class="sidebar">
    <div class="brand">
      <img src="/icon.svg" alt="" width="26" height="26" />
      <span>{t.settings.title}</span>
    </div>
    <button class="nav" class:active={tab === "general"} onclick={() => (tab = "general")}>
      <svg viewBox="0 0 20 20" width="16" height="16" aria-hidden="true"
        ><path d="M10 12.5a2.5 2.5 0 100-5 2.5 2.5 0 000 5z M16.2 11.6l1.3 1-1.6 2.8-1.6-.6a6 6 0 01-1.6.9L12.5 17.5h-3.2l-.3-1.8a6 6 0 01-1.6-.9l-1.6.6-1.6-2.8 1.3-1a6 6 0 010-1.9l-1.3-1 1.6-2.8 1.6.6a6 6 0 011.6-.9L9.3 2.5h3.2l.3 1.8a6 6 0 011.6.9l1.6-.6 1.6 2.8-1.3 1a6 6 0 010 1.9z" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" /></svg
      >
      {t.settings.tabGeneral}
    </button>
    <button class="nav" class:active={tab === "targets"} onclick={() => (tab = "targets")}>
      <svg viewBox="0 0 20 20" width="16" height="16" aria-hidden="true"
        ><circle cx="10" cy="10" r="7" fill="none" stroke="currentColor" stroke-width="1.3" /><circle cx="10" cy="10" r="3.5" fill="none" stroke="currentColor" stroke-width="1.3" /><circle cx="10" cy="10" r="0.9" fill="currentColor" /></svg
      >
      {t.settings.tabTargets}
      {#if targetIssueCount > 0}<span class="badge">{targetIssueCount}</span>{/if}
    </button>
  </nav>

  <main class="content">
    {#if update}
      <div class="banner">
        <span>{t.settings.updateAvailable(update.version)}</span>
        <button class="btn primary small" disabled={installing} onclick={install}>
          {installing ? t.settings.installing : t.settings.installRestart}
        </button>
      </div>
    {/if}

    {#if draft}
      {#if tab === "general"}
        <section>
          <h1>{t.settings.tabGeneral}</h1>
          <Issues issues={generalIssues} />

          <div class="field">
            <span class="label">{t.settings.hotkey}</span>
            <HotkeyField bind:value={draft.hotkey} bind:error={hotkeyError} />
            <span class="hint">{t.hotkey.hint}</span>
          </div>

          <div class="field">
            <label for="vault">{t.settings.vault}</label>
            <FolderField id="vault" bind:value={draft.vault} dialogTitle={t.common.chooseVault} invalid={issuesFor(issues, null, "vault").length > 0} />
            <span class="hint">{t.settings.vaultHint}</span>
            <Issues issues={issuesFor(issues, null, "vault")} />
          </div>

          <div class="group card">
            <Toggle bind:checked={draft.autostart} label={t.settings.autostart} />
            <div class="sep"></div>
            <Toggle bind:checked={draft.always_on_top} label={t.settings.alwaysOnTop} />
          </div>

          <h2>{t.settings.updates}</h2>
          <div class="group card">
            <Toggle bind:checked={draft.check_updates} label={t.settings.checkUpdates} />
            <div class="sep"></div>
            <div class="update-row">
              <span class="hint">{updateMessage || (version ? t.settings.currentVersion(version) : "")}</span>
              <button class="btn small" disabled={checking} onclick={checkNow}>{checking ? t.settings.checking : t.settings.checkNow}</button>
            </div>
          </div>
        </section>
      {:else}
        <section class="wide">
          <h1>{t.targets.heading}</h1>
          <p class="hint intro">{t.targets.hint}</p>
          <TargetEditor bind:settings={draft} bind:selected={selectedTarget} {issues} />
        </section>
      {/if}
    {/if}
  </main>

  <footer class="footer">
    <div class="status">
      {#if saveError}
        <span class="issue">{saveError}</span>
      {:else if blocked}
        <span class="issue">{t.settings.generalIssues} {issues.find((i) => i.severity === "error")?.message}</span>
      {:else if dirty}
        <span class="dim">{t.settings.unsaved}</span>
      {:else if justSaved}
        <span class="ok">✓ {t.settings.saved}</span>
      {/if}
    </div>
    <button class="btn ghost" disabled={!dirty || saving} onclick={discard}>{t.settings.discard}</button>
    <button class="btn primary" disabled={!dirty || blocked || saving} onclick={save}>{saving ? t.settings.saving : t.settings.save}</button>
  </footer>
</div>

<style>
  .layout {
    display: grid;
    grid-template-columns: 200px minmax(0, 1fr);
    grid-template-rows: 1fr auto;
    height: 100%;
  }
  .sidebar {
    grid-row: 1 / span 2;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 18px 10px;
    background: #101013;
    border-right: 1px solid var(--border);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 8px 18px;
    font-family: var(--font-display);
    font-size: 16px;
    font-weight: 600;
  }
  .nav {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 36px;
    padding: 0 10px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text-dim);
    font-weight: 500;
    cursor: pointer;
    text-align: left;
  }
  .nav:hover {
    background: var(--bg-hover);
    color: var(--text);
  }
  .nav.active {
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  .badge {
    margin-left: auto;
    min-width: 18px;
    height: 18px;
    padding: 0 5px;
    border-radius: 9px;
    background: var(--danger);
    color: #fff;
    font-size: 11px;
    font-weight: 700;
    display: grid;
    place-items: center;
  }
  .content {
    min-width: 0;
    overflow-y: auto;
    padding: 24px 28px 32px;
  }
  section {
    max-width: 560px;
  }
  section.wide {
    max-width: 900px;
  }
  h1 {
    margin: 0 0 18px;
    font-family: var(--font-display);
    font-size: 22px;
    font-weight: 600;
  }
  h2 {
    margin: 26px 0 10px;
    font-size: 13px;
    font-weight: 600;
    color: var(--text-dim);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .intro {
    margin: -10px 0 16px;
  }
  .group {
    padding: 4px 16px;
  }
  .sep {
    height: 1px;
    background: var(--border);
  }
  .update-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 0;
  }
  .banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    max-width: 900px;
    margin-bottom: 20px;
    padding: 10px 12px 10px 16px;
    border-radius: var(--radius-lg);
    background: var(--accent-soft);
    border: 1px solid rgba(59, 130, 246, 0.4);
    color: var(--accent-text);
    font-weight: 500;
  }
  .footer {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 20px;
    border-top: 1px solid var(--border);
    background: #17171b;
  }
  .status {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .dim {
    color: var(--text-dim);
  }
  .ok {
    color: var(--success);
  }
</style>
