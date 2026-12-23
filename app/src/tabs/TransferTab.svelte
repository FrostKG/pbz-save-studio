<script lang="ts">
  import { call, pickSave } from "../lib/api";
  import { app, run, show, slotName, slotTime, t, targets } from "../lib/state.svelte";
  import Symbol, { type SymbolName } from "../lib/Symbol.svelte";
  import type { SaveView } from "../lib/types";
  let external = $state(false);
  let file = $state<SaveView | null>(null);
  let source = $state(-1);
  let parts = $state({ cycle: true, gear: true, skills: true, stones: true, flowers: true, dust: true, materials: false });
  const slots = $derived((external ? file?.slots : app.save?.slots.filter((s) => !targets().includes(s.index))) ?? []);
  const chosen = $derived(slots.find((s) => s.index === source) ?? slots.find((s) => s.current) ?? slots[0]);
  const active = $derived(app.save?.slots.find((s) => s.index === app.active));

  const load = async () => { const path = await pickSave(); if (path) await run(async () => { file = await call<SaveView>("open_source", { path }); external = true; source = -1; }); };
  const go = async () => {
    const ok = await run(async () => show(await call<SaveView>("transplant", { slots: targets(), external, source: chosen!.index, parts: $state.snapshot(parts) })));
    if (ok) app.notice = { text: t("tpDone"), bad: false };
  };

  const choices = [["cycle", "backups"], ["gear", "weapon"], ["skills", "skills"], ["stones", "accessory"], ["flowers", "flowers"], ["dust", "medicine"], ["materials", "items"]] as const satisfies readonly (readonly [string, SymbolName])[];
</script>

<h2>{t("tpTitle")}</h2>
<p class="quiet">{t("tpHint")}</p>
<p class="warn small note"><Symbol name="warning" size={16} />{t("tpTest")}</p>
<div class="form">
  <h3>{t("tpFrom")}</h3>
  <div class="row">
    <label class="chip"><input type="radio" name="from" checked={!external} onchange={() => (external = false)} /><Symbol name="save" size={16} />{t("tpThis")}</label>
    <label class="chip"><input type="radio" name="from" checked={external} onchange={() => (file ? (external = true) : load())} /><Symbol name="saves" size={16} />{t("tpFile")}</label>
    <button class="bare" onclick={load}><Symbol name="folder" size={16} />{t("tpPick")}</button>
    {#if external && file}<span class="quiet small path">{file.path}</span>{/if}
  </div>
  <h3>{t("tpSlot")}</h3>
  <div class="row">
    {#each slots as s (s.index)}
      <label class="chip slot"><input type="radio" name="slot" checked={s.index === chosen?.index} onchange={() => (source = s.index)} /><span class="num">{s.cycle + 1}</span><span><b>{slotName(s)}</b><span class="small">{slotTime(s)}</span></span></label>
    {/each}
  </div>
  <h3>{t("tpWhat")}</h3>
  <div class="row">
    {#each choices as [p, symbol]}<label class="chip"><input type="checkbox" bind:checked={parts[p]} /><Symbol name={parts[p] ? "check" : symbol} size={16} />{t(`p_${p}`)}</label>{/each}
  </div>
</div>
<button class="main" disabled={!chosen || !active || !Object.values(parts).some(Boolean)} onclick={go}><Symbol name="transplant" />{active ? t("tpGo", { slot: targets().length > 1 ? t("editing", { n: targets().length }) : slotName(active) }) : ""}</button>

<style>
  p { margin-top: 6px; max-width: 70ch; }
  .note { display: flex; align-items: center; gap: 8px; }
  .form { display: grid; gap: 10px; margin: 22px 0; max-width: 820px; }
  .form h3:not(:first-child) { margin-top: 12px; }
  .path { overflow-wrap: anywhere; }
  .slot { min-height: 56px; gap: 14px; }
  .slot .num { font-size: 28px; }
  .slot > span:last-child { display: grid; line-height: 1.35; }
</style>
