<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorText } from "../lib/api";
  import { t } from "../lib/i18n";
  import { hasErrors, issuesFor, normalizeSettings, toUi } from "../lib/targets";
  import type { JournalTemplateInfo, SaveError, Settings, ValidationIssue } from "../lib/types";
  import FolderField from "../lib/components/FolderField.svelte";
  import HotkeyField from "../lib/components/HotkeyField.svelte";
  import Issues from "../lib/components/Issues.svelte";
  import TargetEditor from "../lib/components/TargetEditor.svelte";
  import Toggle from "../lib/components/Toggle.svelte";

  const TOTAL = 4;

  let step = $state(1);
  let vault = $state("");
  let detected = $state(false);
  let hotkey = $state("Ctrl+Alt+N");
  let hotkeyError = $state("");
  let autostart = $state(true);

  let settings = $state<Settings | null>(null);
  let templateInfo = $state<JournalTemplateInfo | null>(null);
  /** Name of the Journal Target created by Onboarding (it may be renamed). */
  let journalIndex = $state(0);
  let generateTemplate = $state(true);
  let issues = $state<ValidationIssue[]>([]);
  let selectedTarget = $state(0);

  let busy = $state(false);
  let error = $state("");

  const journal = $derived(settings?.targets[journalIndex] ?? null);
  const offerGenerate = $derived(!!journal && !templateInfo?.existing && !journal.template);
  const vaultIssues = $derived(issuesFor(issues, null, "vault"));
  const targetsOk = $derived(!!settings && settings.targets.length >= 1 && !hasErrors(issues));

  // Keep validation current.
  let seq = 0;
  $effect(() => {
    if (!settings) return;
    const json = JSON.stringify(normalizeSettings(settings));
    const mine = ++seq;
    const timer = setTimeout(async () => {
      try {
        const result = await api.validateSettings(JSON.parse(json) as Settings);
        if (mine === seq) issues = result;
      } catch (err) {
        if (mine === seq) error = errorText(err);
      }
    }, 120);
    return () => clearTimeout(timer);
  });

  async function leaveVaultStep() {
    busy = true;
    error = "";
    try {
      templateInfo = await api.journalTemplateInfo(vault);
      if (!settings) {
        settings = toUi(await api.journalSettings(vault, templateInfo.existing));
        settings.hotkey = hotkey;
        journalIndex = 0;
      } else {
        settings.vault = vault;
        const j = settings.targets[journalIndex];
        if (j) j.template = templateInfo.existing ?? "";
      }
      step = 2;
    } catch (err) {
      error = errorText(err);
    } finally {
      busy = false;
    }
  }

  async function next() {
    if (step === 1) return leaveVaultStep();
    if (step < TOTAL) step += 1;
  }

  function back() {
    error = "";
    if (step > 1) step -= 1;
  }

  async function finish() {
    if (!settings || busy) return;
    busy = true;
    error = "";
    settings.hotkey = hotkey;
    settings.autostart = autostart;
    const generateFor = offerGenerate && generateTemplate && journal ? journal.name : null;
    try {
      await api.finishOnboarding(normalizeSettings(settings), generateFor);
    } catch (err) {
      const e = err as SaveError;
      if (e && typeof e === "object" && e.field === "hotkey") {
        hotkeyError = e.message;
        step = 2;
      } else {
        error = errorText(err);
      }
      busy = false;
    }
  }

  onMount(async () => {
    try {
      const defaults = await api.onboardingDefaults();
      hotkey = defaults.hotkey;
      if (defaults.vault) {
        vault = defaults.vault;
        detected = true;
      }
    } catch (err) {
      error = errorText(err);
    }
  });

  const canContinue = $derived(
    step === 1 ? vault.trim().length > 0 && !busy : step === 2 ? !hotkeyError : step === 3 ? targetsOk : true,
  );
</script>

<div class="wrap">
  <header>
    <div class="brand">
      <img src="/icon.svg" alt="" width="34" height="34" />
      <div>
        <h1>{t.onboarding.title}</h1>
        <p class="hint">{t.onboarding.subtitle}</p>
      </div>
    </div>
    <div class="progress" aria-label={t.onboarding.stepOf(step, TOTAL)}>
      {#each Array.from({ length: TOTAL }, (_, i) => i + 1) as n (n)}
        <span class="bar" class:done={n < step} class:current={n === step}></span>
      {/each}
    </div>
    <div class="step-of">{t.onboarding.stepOf(step, TOTAL)}</div>
  </header>

  <main>
    {#if step === 1}
      <h2>{t.onboarding.vaultTitle}</h2>
      <p class="lead">{t.onboarding.vaultText}</p>
      <div class="field">
        <FolderField bind:value={vault} dialogTitle={t.common.chooseVault} placeholder={"C:\\Users\\…\\Obsidian Vault"} />
        <span class="hint">{detected ? t.onboarding.vaultDetected : t.onboarding.vaultMissing}</span>
        <Issues issues={vaultIssues} />
      </div>
    {:else if step === 2}
      <h2>{t.onboarding.hotkeyTitle}</h2>
      <p class="lead">{t.onboarding.hotkeyText}</p>
      <div class="field">
        <HotkeyField bind:value={hotkey} bind:error={hotkeyError} pauseGlobal={false} />
      </div>
    {:else if step === 3 && settings}
      <h2>{t.onboarding.targetsTitle}</h2>
      <p class="lead">{t.onboarding.targetsText}</p>
      {#if journal}
        {#if templateInfo?.existing && journal.template === templateInfo.existing}
          <div class="note">{t.onboarding.journalTemplateFound(templateInfo.existing)}</div>
        {:else if offerGenerate}
          <div class="note">
            <label class="check">
              <input type="checkbox" bind:checked={generateTemplate} />
              {t.onboarding.generateTemplate} <span class="dim">({journal.name})</span>
            </label>
            <div class="hint indent">{t.onboarding.generateTemplateHint(templateInfo?.templatesFolder ?? "")}</div>
          </div>
        {/if}
      {/if}
      <TargetEditor bind:settings bind:selected={selectedTarget} {issues} compact />
    {:else if step === 4}
      <h2>{t.onboarding.autostartTitle}</h2>
      <p class="lead">{t.onboarding.autostartText}</p>
      <div class="card group">
        <Toggle bind:checked={autostart} label={t.onboarding.autostart} />
      </div>
      <p class="hint ready">{t.onboarding.readyHint(hotkey)}</p>
    {/if}

    {#if error}
      <div class="issue error-box">{error}</div>
    {/if}
  </main>

  <footer>
    <button class="btn ghost" onclick={back} disabled={step === 1 || busy}>{t.onboarding.back}</button>
    {#if step < TOTAL}
      <button class="btn primary" onclick={next} disabled={!canContinue}>{t.onboarding.continue}</button>
    {:else}
      <button class="btn primary" onclick={finish} disabled={busy || !targetsOk}>{busy ? t.onboarding.finishing : t.onboarding.finish}</button>
    {/if}
  </footer>
</div>

<style>
  .wrap {
    display: grid;
    grid-template-rows: auto 1fr auto;
    height: 100%;
  }
  header {
    padding: 24px 28px 8px;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: 20px;
    font-weight: 600;
  }
  .brand p {
    margin: 2px 0 0;
  }
  .progress {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 6px;
    margin-top: 20px;
  }
  .bar {
    height: 4px;
    border-radius: 2px;
    background: #2c2c34;
    transition: background 0.2s;
  }
  .bar.done {
    background: rgba(59, 130, 246, 0.55);
  }
  .bar.current {
    background: var(--accent);
  }
  .step-of {
    margin-top: 8px;
    font-size: 12px;
    color: var(--text-faint);
  }
  main {
    overflow-y: auto;
    padding: 8px 28px 20px;
  }
  h2 {
    margin: 10px 0 4px;
    font-family: var(--font-display);
    font-size: 18px;
    font-weight: 600;
  }
  .lead {
    margin: 0 0 18px;
    color: var(--text-dim);
  }
  .note {
    margin-bottom: 14px;
    padding: 12px 14px;
    border-radius: var(--radius-lg);
    background: var(--bg-raised);
    border: 1px solid var(--border);
    font-size: 13.5px;
  }
  .indent {
    margin: 4px 0 0 26px;
  }
  .dim {
    color: var(--text-faint);
  }
  .group {
    padding: 4px 16px;
  }
  .ready {
    margin-top: 18px;
  }
  .error-box {
    margin-top: 14px;
    padding: 8px 12px;
    border-radius: var(--radius);
    background: var(--danger-soft);
  }
  footer {
    display: flex;
    justify-content: space-between;
    padding: 14px 28px;
    border-top: 1px solid var(--border);
    background: #17171b;
  }
</style>
