<script lang="ts">
  import { version } from "../../package.json";
  import { t } from "./state.svelte";
  import Symbol from "./Symbol.svelte";
  let dialog: HTMLDialogElement;
  let text = $state("");
  export async function open() { dialog.showModal(); text ||= (await import("../licenses.txt?raw")).default; }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog bind:this={dialog} onclick={(e) => { if (e.target === dialog) dialog.close(); }}><div>
  <header><div><h2>PBZ Save Studio {version}</h2><p class="quiet small">{t("fanProject")}</p></div><button class="bare square" aria-label={t("cancel")} onclick={() => dialog.close()}><Symbol name="close" size={16} /></button></header>
  <section><h3>{t("licenses")}</h3><pre>{text}</pre></section>
</div></dialog>

<style>
  pre { margin: 10px 0 0; font: 11px/1.5 Consolas, monospace; white-space: pre-wrap; overflow-wrap: anywhere; color: var(--faint); }
</style>
