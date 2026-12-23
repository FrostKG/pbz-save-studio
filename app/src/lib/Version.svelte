<script lang="ts">
  import { app, t } from "./state.svelte";
  import Symbol from "./Symbol.svelte";
  let { full = false }: { full?: boolean } = $props();
  const v = $derived(app.status?.version);
  const hint = $derived(!v ? "" : v.matches ? t("versionOk") : v.installed ? t("versionOther", { t: v.tested, v: v.installed }) : t("versionUnknown", { t: v.tested }));
</script>

{#if v}
  <p class={["small", v.matches ? "quiet" : "warn"]} title={hint}>
    <Symbol name={v.matches ? "verified" : "warning"} size={16} /><span class="label">{full && !v.matches ? hint : t("gameVersion", { v: v.installed ?? "?" })}</span>
  </p>
{/if}

<style>
  p { display: flex; align-items: center; gap: 8px; }
</style>
