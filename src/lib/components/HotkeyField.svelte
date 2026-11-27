<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorText } from "../api";
  import { displayHotkey, recordHotkey } from "../hotkey";
  import { t } from "../i18n";

  let {
    value = $bindable(""),
    error = $bindable(""),
    pauseGlobal = true,
  }: {
    value?: string;
    /** Shown under the field; set by the parent too (e.g. a failed save). */
    error?: string;
    /** Release the app's own hotkey while recording (Settings). */
    pauseGlobal?: boolean;
  } = $props();

  let recording = $state(false);
  let hint = $state("");
  let button: HTMLButtonElement;

  // A reload mid-recording must not leave the app's hotkey released.
  onMount(() => {
    if (pauseGlobal) api.resumeHotkey();
  });

  async function start() {
    if (recording) return;
    recording = true;
    hint = "";
    if (pauseGlobal) await api.pauseHotkey();
  }

  async function stop() {
    if (!recording) return;
    recording = false;
    if (pauseGlobal) await api.resumeHotkey();
  }

  async function onKeydown(e: KeyboardEvent) {
    if (!recording) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    if (e.key === "Escape" && !e.ctrlKey && !e.altKey && !e.metaKey) {
      await stop();
      button?.blur();
      return;
    }
    const result = recordHotkey(e);
    if (result.kind === "pending") return;
    if (result.kind === "needs-modifier") {
      hint = t.hotkey.needsModifier;
      return;
    }
    hint = "";
    try {
      await api.checkHotkey(result.accelerator);
      value = result.accelerator;
      error = "";
    } catch (err) {
      error = errorText(err);
    }
    await stop();
    button?.blur();
  }
</script>

<svelte:window onkeydowncapture={onKeydown} />

<button
  bind:this={button}
  type="button"
  class="hotkey"
  class:recording
  class:invalid={!!error}
  onclick={start}
  onblur={stop}
>
  {#if recording}
    <span class="placeholder">{t.hotkey.recording}</span>
  {:else}
    {#each displayHotkey(value).split(" + ") as part, i (i)}
      {#if i > 0}<span class="plus">+</span>{/if}
      <kbd>{part}</kbd>
    {/each}
    <span class="edit">{t.hotkey.clickToRecord}</span>
  {/if}
</button>
{#if hint}
  <div class="hint">{hint}</div>
{/if}
{#if error}
  <div class="issue">{error}</div>
{/if}

<style>
  .hotkey {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    height: 40px;
    padding: 0 10px;
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    cursor: pointer;
    text-align: left;
    outline: none;
  }
  .hotkey:hover {
    border-color: var(--border-strong);
  }
  .hotkey.recording {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .hotkey.invalid {
    border-color: rgba(248, 113, 113, 0.6);
  }
  kbd {
    font-family: var(--font);
    font-size: 12.5px;
    font-weight: 600;
    min-width: 26px;
    text-align: center;
    padding: 3px 8px;
    border-radius: 6px;
    background: #2a2a32;
    border: 1px solid #3a3a44;
    border-bottom-width: 2px;
    color: var(--text);
  }
  .plus {
    color: var(--text-faint);
    font-size: 12px;
  }
  .edit {
    margin-left: auto;
    font-size: 12px;
    color: var(--text-faint);
  }
  .placeholder {
    color: var(--accent-text);
    font-size: 13px;
  }
</style>
