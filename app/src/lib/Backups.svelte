<script lang="ts">
  import { call } from "./api";
  import { app, run, show, t } from "./state.svelte";
  import Symbol from "./Symbol.svelte";
  import type { SaveView } from "./types";
  let dialog: HTMLDialogElement;
  let list = $state<{ file: string; size: number }[]>([]);
  // Set when restoring a save that would not open.
  let target = $state<string | null>(null);
  export async function open(path: string | null = null) {
    target = path;
    if (await run(async () => { list = await call("backups", path ? { path } : null); })) dialog.showModal();
  }
  const when = (f: string) => f.replace(/^PBZSaveGame_(\d{4})(\d\d)(\d\d)-(\d\d)(\d\d)(\d\d).*$/, "$1.$2.$3 $4:$5:$6");
  async function restore(value: string) {
    const ok = await run(async () => show(await call<SaveView>(target ? "recover" : "restore", target ? { path: target, value } : { value })));
    dialog.close();
    if (ok) app.broken = null;
    if (ok) app.notice = { text: t("restored"), bad: false };
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog bind:this={dialog} onclick={(e) => { if (e.target === dialog) dialog.close(); }}><div>
  <header><div><h2>{t("backups")}</h2><p class="quiet small">{t("backupsHint")} {app.save?.dirty ? t("restoreDirty") : ""}</p><p class="quiet small where">{app.status?.backups}</p></div><button class="bare square" aria-label={t("cancel")} onclick={() => dialog.close()}><Symbol name="close" size={16} /></button></header>
  <section>
    {#each list as b (b.file)}<div class="row"><span>{when(b.file)}</span><span class="quiet small">{(b.size / 1048576).toFixed(1)} MB</span><button class="push" disabled={app.busy} onclick={() => restore(b.file)}><Symbol name="backups" size={16} />{t("restore")}</button></div>
    {:else}<p class="quiet">{t("noBackups")}</p>{/each}
  </section>
</div></dialog>

<style>
  .where { margin-top: 6px; overflow-wrap: anywhere; user-select: text; }
  section .row { border-top: 1px solid var(--line); padding: 10px 0; font-variant-numeric: tabular-nums; }
</style>
