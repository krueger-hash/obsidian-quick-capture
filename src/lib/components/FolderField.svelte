<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { t } from "../i18n";

  let {
    value = $bindable(""),
    placeholder = "",
    dialogTitle = t.common.chooseFolder,
    invalid = false,
    clearable = false,
    id = undefined,
  }: {
    value?: string | null;
    placeholder?: string;
    dialogTitle?: string;
    invalid?: boolean;
    clearable?: boolean;
    id?: string;
  } = $props();

  async function browse() {
    const picked = await open({ directory: true, multiple: false, title: dialogTitle, defaultPath: value || undefined });
    if (typeof picked === "string") value = picked;
  }
</script>

<div class="folder">
  <input {id} class="text-input" class:invalid type="text" spellcheck="false" bind:value {placeholder} />
  {#if clearable && value}
    <button class="btn ghost" type="button" onclick={() => (value = "")}>{t.common.clear}</button>
  {/if}
  <button class="btn" type="button" onclick={browse}>{t.common.browse}</button>
</div>

<style>
  .folder {
    display: flex;
    gap: 8px;
  }
  .folder input {
    flex: 1;
    min-width: 0;
  }
</style>
