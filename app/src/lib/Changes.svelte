<script lang="ts">
  import { call, pickTarget } from "./api";
  import { app, has, run, show, slotName, t } from "./state.svelte";
  import Symbol from "./Symbol.svelte";
  import type { Change, SaveView, SlotChanges } from "./types";
  let dialog: HTMLDialogElement;
  let list = $state<SlotChanges[]>([]);
  export async function open() { if (await run(async () => { list = await call<SlotChanges[]>("changes"); })) dialog.showModal(); }

  const cycles = ["AcquiredCycle", "FirstAcquiredCycle", "CycleCount"];
  const value = (name: string, v: unknown) => (v === null ? "0" : typeof v === "number" && cycles.includes(name) ? String(v + 1) : String(v));
  const label = (n: string) => (has(`f_${n}`) ? t(`f_${n}` as "f_Dust") : null);
  const skill = (n: string) => { const [, key, no] = n.match(/^(?:Top|Bottom)?(\D+)(\d+)$/) ?? []; return key && has(key) ? `${t(key)} ${no === "8" ? t("finalNode") : t("step", { n: Number(no) + (n.startsWith("Bottom") ? 4 : 0) })}` : n; };
  const line = (c: Change) => c.action === "removed" ? "" : c.fields.filter((f) => c.section === "Abilities" || label(f.name)).filter((f) => c.action !== "added" || /Level|Amount|Reincarnation/.test(f.name))
    .map((f) => `${c.section === "Abilities" ? skill(f.name) : label(f.name)} ${c.action === "added" ? value(f.name, f.after) : `${value(f.name, f.before)} → ${value(f.name, f.after)}`}`).join(", ");
  // Items that only moved to the new playthrough are summed up in one line.
  const moved = (c: Change) => c.action === "changed" && c.fields.every((f) => cycles.includes(f.name)) && c.section !== "PBZGameSystem";
  const sections = (s: SlotChanges) => [...Map.groupBy(s.changes.filter((c) => !moved(c)), (c) => c.section)].map(([sec, rows]) => ({ sec, rows }));

  async function commit() {
    const ok = await run(async () => { const r = await call<{ save: SaveView }>("commit"); await show(r.save); });
    dialog.close();
    if (ok) app.notice = { text: t("saved"), bad: false };
  }
  async function exportCopy() {
    const path = await pickTarget();
    if (!path) return;
    const ok = await run(async () => { await call("export", { path }); });
    dialog.close();
    if (ok) app.notice = { text: t("exported"), bad: false };
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog bind:this={dialog} onclick={(e) => { if (e.target === dialog) dialog.close(); }}><div>
  <header><div><h2>{t("changes")}</h2><p class="quiet small">{t("saveHint")}</p></div><button class="bare square" aria-label={t("cancel")} onclick={() => dialog.close()}><Symbol name="close" size={16} /></button></header>
  <section>
    {#each list as s}
      <h3>{slotName({ name: s.slot })}</h3>
      {#each sections(s) as { sec, rows }}
        <details open={rows.length <= 12}>
          <summary><Symbol name="go" size={12} />{has(sec) ? t(sec) : sec} <span class="quiet">{rows.length}</span></summary>
          <ul>{#each rows as c}<li class={c.action}><b>{c.name || c.id || (has(c.section) ? t(c.section) : c.section)}</b><span class="tag">{t(c.action)}</span><span class="quiet small">{line(c)}</span></li>{/each}</ul>
        </details>
      {/each}
      {#if s.changes.some(moved)}<p class="quiet small moved">{t("moved", { n: s.changes.filter(moved).length })}</p>{/if}
    {/each}
  </section>
  <footer class="row">
    <button disabled={app.busy} onclick={exportCopy}><Symbol name="copy" size={16} />{t("exportAs")}</button>
    <button class="main push" disabled={app.busy} onclick={commit}><Symbol name="save" size={16} />{t("saveNow")}</button>
  </footer>
</div></dialog>

<style>
  h3 { position: sticky; top: 0; z-index: 1; padding: 10px 0 6px; background: var(--panel); }
  summary { display: flex; align-items: center; gap: 8px; padding: 6px 0; cursor: pointer; list-style: none; }
  summary :global(span:first-child) { transition: rotate var(--quick); }
  details[open] summary :global(span:first-child) { rotate: 90deg; }
  ul { list-style: none; margin: 0 0 8px; padding: 0; }
  li { display: grid; grid-template-columns: 1fr auto; gap: 0 12px; align-items: center; padding: 7px 0 7px 14px; margin-left: 5px; border-left: 2px solid var(--line); }
  li.added { border-color: var(--brass); }
  li.removed { border-color: var(--cut); }
  li .small { grid-column: 1 / -1; }
  .moved { margin-top: 8px; }
</style>
