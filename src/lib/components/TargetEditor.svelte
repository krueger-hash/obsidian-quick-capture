<script lang="ts">
  import { api, errorText } from "../api";
  import { t } from "../i18n";
  import { issuesFor, matchRuleOfKind, newTarget, withMode, toUi, normalizeSettings } from "../targets";
  import type { MatchRule, Settings, ValidationIssue } from "../types";
  import FolderField from "./FolderField.svelte";
  import Issues from "./Issues.svelte";

  let {
    settings = $bindable(),
    issues = [],
    selected = $bindable(0),
    compact = false,
  }: {
    settings: Settings;
    issues?: ValidationIssue[];
    selected?: number;
    /** Stacked layout for the narrow Onboarding window. */
    compact?: boolean;
  } = $props();

  let removeError = $state("");

  const target = $derived(settings.targets[selected]);
  const knownFields = ["name", "vault", "template", "folder", "filename", "line_prefix", "match", "mode"];
  const otherIssues = $derived(
    target ? issues.filter((i) => i.target === target.name && !knownFields.some((f) => i.field === f || i.field.startsWith(f + ".") || i.field.startsWith(f + "["))) : [],
  );

  function targetHasIssue(name: string, severity: "error" | "warning") {
    return issues.some((i) => i.target === name && i.severity === severity);
  }

  function add() {
    settings.targets.push(newTarget(settings));
    selected = settings.targets.length - 1;
  }

  async function remove(index: number) {
    removeError = "";
    const name = settings.targets[index].name;
    try {
      const updated = toUi(await api.removeTarget(normalizeSettings(settings), name));
      settings.targets = updated.targets;
      settings.default_target = updated.default_target;
      selected = Math.min(index, settings.targets.length - 1);
    } catch (err) {
      removeError = errorText(err);
    }
  }

  function move(index: number, delta: number) {
    const to = index + delta;
    if (to < 0 || to >= settings.targets.length) return;
    const [item] = settings.targets.splice(index, 1);
    settings.targets.splice(to, 0, item);
    if (selected === index) selected = to;
    else if (selected === to) selected = index;
  }

  function rename(e: Event) {
    const value = (e.currentTarget as HTMLInputElement).value;
    if (settings.default_target === target.name) settings.default_target = value;
    target.name = value;
  }

  function setMode(mode: "new_note" | "append") {
    if (target.mode === mode) return;
    settings.targets[selected] = withMode(target, mode);
  }

  function setMatchKind(kind: MatchRule["kind"]) {
    if (target.mode !== "append" || target.match.kind === kind) return;
    target.match = matchRuleOfKind(kind);
  }

  function addCondition() {
    if (target.mode === "append" && target.match.kind === "property") {
      target.match.conditions.push({ property: "", op: "equals", value: "" });
    }
  }

  function removeCondition(i: number) {
    if (target.mode === "append" && target.match.kind === "property") {
      target.match.conditions.splice(i, 1);
    }
  }
</script>

<div class="editor" class:compact>
  <div class="list-col">
    <ul class="list" role="listbox">
      {#each settings.targets as item, i (i)}
        <li class="row" class:selected={i === selected}>
          <button
            class="star"
            class:on={item.name === settings.default_target}
            title={item.name === settings.default_target ? t.targets.isDefault : t.targets.makeDefault}
            aria-label={t.targets.makeDefault}
            onclick={() => (settings.default_target = item.name)}
          >
            <svg viewBox="0 0 20 20" width="15" height="15" aria-hidden="true">
              <path
                d="M10 1.8l2.47 5.18 5.68.7-4.19 3.93 1.08 5.63L10 14.48 4.96 17.24l1.08-5.63L1.85 7.68l5.68-.7z"
                fill={item.name === settings.default_target ? "currentColor" : "none"}
                stroke="currentColor"
                stroke-width="1.4"
                stroke-linejoin="round"
              />
            </svg>
          </button>
          <button class="name" onclick={() => (selected = i)}>
            <span class="label-text">{item.name || "—"}</span>
            {#if targetHasIssue(item.name, "error")}
              <span class="dot error" aria-hidden="true"></span>
            {:else if targetHasIssue(item.name, "warning")}
              <span class="dot warning" aria-hidden="true"></span>
            {/if}
            <span class="mode">{item.mode === "new_note" ? t.targets.modeNewNote : t.targets.modeAppend}</span>
          </button>
          <span class="row-actions">
            <button class="icon-btn" title={t.targets.moveUp} aria-label={t.targets.moveUp} disabled={i === 0} onclick={() => move(i, -1)}>
              <svg viewBox="0 0 16 16" width="12" height="12"><path d="M4 10l4-4 4 4" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" /></svg>
            </button>
            <button
              class="icon-btn"
              title={t.targets.moveDown}
              aria-label={t.targets.moveDown}
              disabled={i === settings.targets.length - 1}
              onclick={() => move(i, 1)}
            >
              <svg viewBox="0 0 16 16" width="12" height="12"><path d="M4 6l4 4 4-4" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" /></svg>
            </button>
            <button
              class="icon-btn danger"
              title={settings.targets.length <= 1 ? t.targets.deleteLastDisabled : t.targets.delete}
              aria-label={t.targets.delete}
              disabled={settings.targets.length <= 1}
              onclick={() => remove(i)}
            >
              <svg viewBox="0 0 16 16" width="13" height="13"
                ><path d="M3.5 4.5h9M6.5 4.5V3h3v1.5M5 4.5l.6 8.5h4.8l.6-8.5" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" /></svg
              >
            </button>
          </span>
        </li>
      {/each}
    </ul>
    <button class="btn small add" onclick={add}>{t.targets.add}</button>
    {#if removeError}<div class="issue">{removeError}</div>{/if}
  </div>

  {#if target}
    <div class="form card">
      <Issues issues={otherIssues} />

      <div class="field">
        <label for="t-name">{t.targets.name}</label>
        <input
          id="t-name"
          class="text-input"
          class:invalid={issuesFor(issues, target.name, "name").some((i) => i.severity === "error")}
          value={target.name}
          oninput={rename}
          spellcheck="false"
        />
        <Issues issues={issuesFor(issues, target.name, "name")} />
      </div>

      <div class="field">
        <span class="label">{t.targets.mode}</span>
        <div class="segmented">
          <button class:active={target.mode === "new_note"} onclick={() => setMode("new_note")}>{t.targets.modeNewNote}</button>
          <button class:active={target.mode === "append"} onclick={() => setMode("append")}>{t.targets.modeAppend}</button>
        </div>
        <span class="hint">{target.mode === "new_note" ? t.targets.modeNewNoteHint : t.targets.modeAppendHint}</span>
      </div>

      {#if target.mode === "new_note"}
        <div class="grid2">
          <div class="field">
            <label for="t-folder">{t.targets.folder}</label>
            <input id="t-folder" class="text-input mono" bind:value={target.folder} placeholder={t.common.vaultRoot} spellcheck="false" />
            <span class="hint">{t.targets.folderHint}</span>
            <Issues issues={issuesFor(issues, target.name, "folder")} />
          </div>
          <div class="field">
            <label for="t-filename">{t.targets.filename}</label>
            <input
              id="t-filename"
              class="text-input mono"
              class:invalid={issuesFor(issues, target.name, "filename").some((i) => i.severity === "error")}
              bind:value={target.filename}
              spellcheck="false"
            />
            <span class="hint">{t.targets.filenameHint}</span>
            <Issues issues={issuesFor(issues, target.name, "filename")} />
          </div>
        </div>
      {:else}
        <div class="field">
          <span class="label">{t.targets.matchRule}</span>
          <div class="segmented">
            <button class:active={target.match.kind === "path"} onclick={() => setMatchKind("path")}>{t.targets.pathPattern}</button>
            <button class:active={target.match.kind === "property"} onclick={() => setMatchKind("property")}>{t.targets.propertyRule}</button>
          </div>
        </div>

        {#if target.match.kind === "path"}
          <div class="field">
            <label for="t-path">{t.targets.pathPattern}</label>
            <input
              id="t-path"
              class="text-input mono"
              class:invalid={issuesFor(issues, target.name, "match").some((i) => i.severity === "error")}
              bind:value={target.match.path}
              placeholder={"Daily/{{date}}.md"}
              spellcheck="false"
            />
            <span class="hint">{t.targets.pathPatternHint}</span>
            <Issues issues={issuesFor(issues, target.name, "match")} />
          </div>
        {:else}
          <div class="sub card">
            <div class="field">
              <label for="t-sfolder">{t.targets.searchFolder}</label>
              <input id="t-sfolder" class="text-input mono" bind:value={target.match.folder} placeholder={t.common.vaultRoot} spellcheck="false" />
              <label class="check sub-check">
                <input type="checkbox" bind:checked={target.match.include_subfolders} />
                {t.targets.includeSubfolders}
              </label>
            </div>

            <div class="field">
              <span class="label">{t.targets.conditions}</span>
              {#each target.match.conditions as condition, ci (ci)}
                <div class="condition">
                  <input class="text-input mono" bind:value={condition.property} placeholder={t.targets.property} spellcheck="false" />
                  <select class="text-input" bind:value={condition.op}>
                    <option value="equals">{t.targets.opEquals}</option>
                    <option value="contains">{t.targets.opContains}</option>
                  </select>
                  <input class="text-input mono" bind:value={condition.value} placeholder={t.targets.value} spellcheck="false" />
                  <button class="icon-btn" title={t.targets.removeCondition} aria-label={t.targets.removeCondition} onclick={() => removeCondition(ci)}>
                    <svg viewBox="0 0 12 12" width="10" height="10"><path d="M2 2l8 8M10 2l-8 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" /></svg>
                  </button>
                </div>
              {/each}
              <div><button class="btn small ghost" onclick={addCondition}>{t.targets.addCondition}</button></div>
              <Issues issues={issuesFor(issues, target.name, "match.conditions", "match.folder")} />
            </div>

            <div class="field last">
              <label for="t-create">{t.targets.createAt}</label>
              <input
                id="t-create"
                class="text-input mono"
                class:invalid={issuesFor(issues, target.name, "match.create_at").some((i) => i.severity === "error")}
                bind:value={target.match.create_at}
                placeholder={"{{date}} Journal.md"}
                spellcheck="false"
              />
              <span class="hint">{t.targets.createAtHint}</span>
              <Issues issues={issuesFor(issues, target.name, "match.create_at")} />
            </div>
          </div>
        {/if}

        <div class="field">
          <label for="t-prefix">{t.targets.linePrefix} <span class="optional">({t.common.optional})</span></label>
          <input id="t-prefix" class="text-input mono" bind:value={target.line_prefix} placeholder={"- "} spellcheck="false" />
          <span class="hint">{t.targets.linePrefixHint}</span>
          <Issues issues={issuesFor(issues, target.name, "line_prefix")} />
        </div>
      {/if}

      <div class="field">
        <label for="t-template">{t.targets.template} <span class="optional">({t.common.optional})</span></label>
        <input
          id="t-template"
          class="text-input mono"
          class:invalid={issuesFor(issues, target.name, "template").length > 0}
          bind:value={target.template}
          placeholder={"Templates/Journal Template.md"}
          spellcheck="false"
        />
        <span class="hint">{t.targets.templateHint}</span>
        <Issues issues={issuesFor(issues, target.name, "template")} />
      </div>

      <div class="field last">
        <label for="t-vault">{t.targets.vaultOverride} <span class="optional">({t.common.optional})</span></label>
        <FolderField id="t-vault" bind:value={target.vault} clearable dialogTitle={t.common.chooseVault} invalid={issuesFor(issues, target.name, "vault").length > 0} />
        <span class="hint">{t.targets.vaultOverrideHint}</span>
        <Issues issues={issuesFor(issues, target.name, "vault")} />
      </div>
    </div>
  {/if}
</div>

<style>
  .editor {
    display: grid;
    grid-template-columns: 240px minmax(0, 1fr);
    gap: 16px;
    align-items: start;
  }
  .editor.compact {
    grid-template-columns: minmax(0, 1fr);
  }
  .form {
    min-width: 0;
  }
  .list-col {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .list {
    list-style: none;
    margin: 0;
    padding: 4px;
    background: var(--bg-raised);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 2px 4px 2px 2px;
    border-radius: 8px;
  }
  .row:hover {
    background: var(--bg-hover);
  }
  .row.selected {
    background: var(--accent-soft);
    box-shadow: inset 0 0 0 1px rgba(59, 130, 246, 0.35);
  }
  .star {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border: none;
    background: transparent;
    color: var(--text-faint);
    cursor: pointer;
    border-radius: 6px;
  }
  .star:hover {
    color: var(--warn);
  }
  .star.on {
    color: var(--warn);
  }
  .name {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    height: 32px;
    padding: 0 4px;
    border: none;
    background: transparent;
    cursor: pointer;
    text-align: left;
  }
  .label-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 500;
  }
  .mode {
    margin-left: auto;
    font-size: 11px;
    color: var(--text-faint);
    white-space: nowrap;
  }
  .dot {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .dot.error {
    background: var(--danger);
  }
  .dot.warning {
    background: var(--warn);
  }
  .row-actions {
    display: none;
  }
  .row:hover .row-actions,
  .row.selected .row-actions {
    display: flex;
  }
  .row:hover .mode,
  .row.selected .mode {
    display: none;
  }
  .row-actions .icon-btn {
    width: 24px;
    height: 24px;
  }
  .icon-btn.danger:hover:not(:disabled) {
    color: var(--danger);
  }
  .add {
    align-self: flex-start;
  }
  .grid2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0 12px;
  }
  .compact .grid2 {
    grid-template-columns: 1fr;
  }
  .sub {
    padding: 14px;
    margin-bottom: 16px;
    background: var(--bg);
  }
  .sub-check {
    margin-top: 4px;
    font-size: 13px;
  }
  .condition {
    display: grid;
    grid-template-columns: 1fr 104px 1fr 28px;
    gap: 6px;
    align-items: center;
  }
  select.text-input {
    padding: 0 6px;
  }
  .field.last {
    margin-bottom: 0;
  }
</style>
