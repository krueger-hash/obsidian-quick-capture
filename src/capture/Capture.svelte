<script lang="ts">
  import { onMount, tick } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
  import { api, errorText, CAPTURE_OPEN_EVENT, SETTINGS_CHANGED_EVENT } from "../lib/api";
  import { t } from "../lib/i18n";
  import type { DestinationView } from "../lib/types";

  // Must match MARGIN / panel width in src-tauri/src/capture.rs.
  const MARGIN = 18;
  const PANEL_WIDTH = 520;
  const LINE_HEIGHT = 24;
  const MAX_LINES = 10;

  const appWindow = getCurrentWindow();

  let targets = $state<string[]>([]);
  let defaultIndex = $state(0);
  let index = $state(0);
  let text = $state("");
  let error = $state("");
  let sending = $state(false);

  let dest = $state<DestinationView | null>(null);
  let destError = $state("");
  let resolveSeq = 0;

  let textarea: HTMLTextAreaElement;
  let panel: HTMLDivElement;

  const currentTarget = $derived(targets[index] ?? "");
  const several = $derived(dest?.kind === "append" && dest.matches.length > 1);
  const destText = $derived.by(() => {
    if (destError) return destError;
    if (!dest) return "";
    switch (dest.kind) {
      case "new_note":
        return t.capture.destNewNote(dest.path);
      case "append_to_new":
        return t.capture.destAppendToNew(dest.path);
      case "append":
        return several ? t.capture.destSeveral(dest.path, dest.matches.length) : t.capture.destAppend(dest.path);
    }
  });
  const destTitle = $derived(several && dest ? t.capture.matchesTooltip(dest.matches) : "");

  async function loadTargets() {
    try {
      const result = await api.captureTargets();
      targets = result.targets;
      defaultIndex = result.defaultIndex;
    } catch {
      targets = [];
      defaultIndex = 0;
    }
    if (index >= targets.length) index = defaultIndex;
  }

  async function refreshDestination() {
    const seq = ++resolveSeq;
    const name = currentTarget;
    if (!name) {
      dest = null;
      destError = "";
      return;
    }
    try {
      const view = await api.resolveDestination(name);
      if (seq !== resolveSeq) return;
      dest = view;
      destError = "";
    } catch (err) {
      if (seq !== resolveSeq) return;
      dest = null;
      destError = errorText(err);
    }
  }

  function autogrow() {
    if (!textarea) return;
    textarea.style.height = "auto";
    const max = LINE_HEIGHT * MAX_LINES;
    const wanted = textarea.scrollHeight;
    textarea.style.height = `${Math.min(wanted, max)}px`;
    textarea.style.overflowY = wanted > max ? "auto" : "hidden";
  }

  function focusInput() {
    textarea?.focus();
  }

  /** Empty Capture, Default Target selected. */
  async function reset() {
    text = "";
    error = "";
    index = defaultIndex;
    await tick();
    autogrow();
  }

  function selectTarget(i: number) {
    if (targets.length === 0) return;
    index = ((i % targets.length) + targets.length) % targets.length;
    error = "";
    refreshDestination();
    focusInput();
  }

  async function send() {
    if (sending || !text.trim() || !currentTarget) return;
    sending = true;
    error = "";
    try {
      await api.sendCapture(currentTarget, text);
      await reset();
      await api.hideCapture();
    } catch (err) {
      error = errorText(err);
      focusInput();
    } finally {
      sending = false;
    }
  }

  async function cancel() {
    await reset();
    await api.hideCapture();
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === "Enter" && e.ctrlKey) {
      e.preventDefault();
      send();
    } else if (e.key === "Escape") {
      e.preventDefault();
      cancel();
    } else if (e.key === "Tab") {
      // Tab never inserts a tab or moves focus: it cycles Targets.
      e.preventDefault();
      selectTarget(index + (e.shiftKey ? -1 : 1));
    }
  }

  async function fitWindow() {
    if (!panel) return;
    const height = Math.ceil(panel.getBoundingClientRect().height) + MARGIN * 2;
    await appWindow.setSize(new LogicalSize(PANEL_WIDTH + MARGIN * 2, height));
  }

  onMount(() => {
    const unlisten: Array<Promise<() => void>> = [];

    unlisten.push(
      listen<{ wasHidden: boolean }>(CAPTURE_OPEN_EVENT, async (event) => {
        if (event.payload.wasHidden) {
          await loadTargets();
          await reset();
          refreshDestination();
        }
        focusInput();
      }),
    );
    unlisten.push(
      listen(SETTINGS_CHANGED_EVENT, async () => {
        const previous = currentTarget;
        await loadTargets();
        const kept = targets.indexOf(previous);
        index = kept >= 0 ? kept : defaultIndex;
        refreshDestination();
      }),
    );
    unlisten.push(
      appWindow.onFocusChanged(({ payload: focused }) => {
        if (focused) focusInput();
      }),
    );

    const observer = new ResizeObserver(() => fitWindow());
    observer.observe(panel);

    loadTargets().then(() => {
      index = defaultIndex;
      refreshDestination();
    });
    autogrow();
    focusInput();

    return () => {
      observer.disconnect();
      unlisten.forEach((p) => p.then((fn) => fn()));
    };
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div class="shell">
  <div class="panel" bind:this={panel}>
    <div class="strip" data-tauri-drag-region>
      <button class="close" tabindex="-1" title={t.capture.cancel} aria-label={t.capture.cancel} onclick={cancel}>
        <svg viewBox="0 0 12 12" width="10" height="10" aria-hidden="true">
          <path d="M2 2 L10 10 M10 2 L2 10" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
        </svg>
      </button>
    </div>

    <textarea
      bind:this={textarea}
      bind:value={text}
      oninput={autogrow}
      rows="1"
      spellcheck="true"
      placeholder={t.capture.placeholder}
      aria-label={t.capture.placeholder}
    ></textarea>

    {#if error}
      <div class="error" role="alert">{error}</div>
    {/if}

    <div class="bottom">
      <div class="pills" role="tablist" aria-label={t.capture.targetsLabel}>
        {#each targets as name, i (name)}
          <button
            class="pill"
            class:active={i === index}
            role="tab"
            aria-selected={i === index}
            tabindex="-1"
            onmousedown={(e) => e.preventDefault()}
            onclick={() => selectTarget(i)}>{name}</button
          >
        {/each}
      </div>
      <button
        class="send"
        tabindex="-1"
        disabled={sending}
        onmousedown={(e) => e.preventDefault()}
        onclick={send}
      >
        <span>{sending ? t.capture.sending : t.capture.send}</span>
        <kbd>{t.capture.sendHint}</kbd>
      </button>
    </div>

    <div class="dest" class:warn={several && !destError} class:bad={!!destError} title={destTitle || destText}>
      {destText || " "}
    </div>
  </div>
</div>

<style>
  :global(html),
  :global(body.page-capture) {
    background: transparent !important;
  }

  .shell {
    padding: 18px;
  }

  .panel {
    position: relative;
    display: flex;
    flex-direction: column;
    width: 520px;
    padding: 0 18px 14px;
    border-radius: 16px;
    background:
      linear-gradient(180deg, rgba(255, 255, 255, 0.045), rgba(255, 255, 255, 0) 56px),
      rgba(12, 12, 15, 0.9);
    border: 1px solid rgba(255, 255, 255, 0.085);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.06),
      0 10px 18px -6px rgba(0, 0, 0, 0.55),
      0 2px 6px rgba(0, 0, 0, 0.35);
  }

  .strip {
    height: 26px;
    margin: 0 -18px;
    border-radius: 16px 16px 0 0;
    display: flex;
    justify-content: flex-end;
    align-items: flex-start;
    padding: 7px 8px 0 0;
  }

  .close {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: rgba(255, 255, 255, 0.38);
    cursor: pointer;
    transition:
      background 0.12s,
      color 0.12s;
  }

  .close:hover {
    background: rgba(255, 255, 255, 0.1);
    color: rgba(255, 255, 255, 0.85);
  }

  textarea {
    display: block;
    width: 100%;
    min-height: 48px;
    margin: 0;
    padding: 0 2px;
    resize: none;
    border: none;
    outline: none;
    background: transparent;
    color: #f4f4f7;
    caret-color: #5b9bff;
    font-family: var(--font);
    font-size: 16px;
    line-height: 24px;
    overflow-y: hidden;
  }

  textarea::placeholder {
    color: rgba(255, 255, 255, 0.3);
  }

  textarea::selection {
    background: rgba(59, 130, 246, 0.45);
  }

  .error {
    overflow-wrap: anywhere;
    margin-top: 8px;
    padding: 6px 10px;
    border-radius: 8px;
    background: rgba(248, 113, 113, 0.1);
    color: #fca5a5;
    font-size: 12.5px;
    line-height: 1.35;
    user-select: text;
  }

  .bottom {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 12px;
    margin-top: 12px;
  }

  .pills {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    min-width: 0;
  }

  .pill {
    height: 26px;
    max-width: 180px;
    padding: 0 11px;
    border: 1px solid rgba(255, 255, 255, 0.07);
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.055);
    color: rgba(255, 255, 255, 0.62);
    font-size: 12.5px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    cursor: pointer;
    transition:
      background 0.12s,
      color 0.12s,
      border-color 0.12s;
  }

  .pill:hover:not(.active) {
    background: rgba(255, 255, 255, 0.1);
    color: rgba(255, 255, 255, 0.88);
  }

  .pill.active {
    background: #3b82f6;
    border-color: #4b8df8;
    color: #fff;
    box-shadow: 0 0 0 3px rgba(59, 130, 246, 0.18);
  }

  .send {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 12px 0 14px;
    border: none;
    border-radius: 9px;
    background: #3b82f6;
    color: #fff;
    font-size: 13.5px;
    font-weight: 600;
    cursor: pointer;
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.18),
      0 1px 2px rgba(0, 0, 0, 0.4);
    transition:
      background 0.12s,
      opacity 0.12s;
  }

  .send:hover:not(:disabled) {
    background: #5592f8;
  }

  .send:disabled {
    opacity: 0.6;
    cursor: default;
  }

  kbd {
    font-family: var(--font);
    font-size: 11px;
    font-weight: 500;
    padding: 1px 5px;
    border-radius: 5px;
    background: rgba(255, 255, 255, 0.16);
    color: rgba(255, 255, 255, 0.85);
  }

  .dest {
    margin-top: 9px;
    padding-left: 2px;
    font-size: 12px;
    color: rgba(255, 255, 255, 0.42);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-variant-numeric: tabular-nums;
  }

  .dest.warn {
    color: #fbbf24;
  }

  .dest.bad {
    color: #f87171;
  }
</style>
