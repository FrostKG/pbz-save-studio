<script lang="ts">
  import Icon from "../lib/Icon.svelte";
  import { edit, t } from "../lib/state.svelte";
  import Stepper from "../lib/Stepper.svelte";
  import Symbol from "../lib/Symbol.svelte";
  import type { Goods } from "../lib/types";
  let { list, dust }: { list: Goods[]; dust: number } = $props();
  let query = $state("");
  const match = $derived(list.filter((g) => `${g.name ?? ""} ${g.id}`.toLowerCase().includes(query.trim().toLowerCase())));
  const locked = $derived(match.filter((g) => !g.editable && g.amount > 0));
</script>

{#snippet cards(rows: Goods[])}
  <div class="grid">
    {#each rows as g (g.id)}
      <div class={["card", { none: !g.amount }]} title={g.description}>
        <span class="art"><Icon kind="goods" id={g.id} /></span><b class="name" title={g.name ?? g.id}>{g.name ?? g.id}</b>
        {#if g.editable}<Stepper value={g.amount} max={99999} label={g.name ?? g.id} onset={(amount) => edit({ type: "set_amount", id: g.id, amount })} />{:else}<span class="num">{g.amount}</span>{/if}
      </div>
    {:else}<p class="quiet">{t("none")}</p>{/each}
  </div>
{/snippet}

<div class="row">
  <label class="search"><Symbol name="search" size={15} /><input type="search" placeholder={t("search")} aria-label={t("search")} bind:value={query} /></label>
  <span class="push">{t("dust")}</span><Stepper value={dust} max={999999999} label={t("dust")} wide onset={(value) => edit({ type: "set_dust", value })} />
</div>
<h3>{t("stones")}</h3>
{@render cards(match.filter((g) => g.group === "stone"))}
<h3>{t("materials")}</h3>
{@render cards(match.filter((g) => g.group === "material"))}
<details>
  <summary><Symbol name="lock" size={14} />{t("readOnly")} <span class="quiet">{locked.length}</span></summary>
  <p class="quiet small">{t("readOnlyHint")}</p>
  {@render cards(locked)}
</details>

<style>
  h3, details { margin-top: 24px; }
  summary { display: flex; align-items: center; gap: 8px; cursor: pointer; font-weight: 600; list-style: none; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(164px, 1fr)); gap: 12px; margin-top: 10px; }
  .card { display: flex; flex-direction: column; align-items: center; gap: 8px; padding-bottom: 12px; border: 1px solid var(--line); border-radius: 8px; background: var(--panel); overflow: hidden; transition: border-color var(--quick); }
  .card:hover { border-color: var(--faint); }
  .art { position: relative; width: 100%; aspect-ratio: 1.1; }
  .art > :global(.plate) { position: absolute; inset: 0; }
  .art :global(img) { transition: scale var(--settle); }
  .card:hover .art :global(img) { scale: 1.07; }
  .name { flex: 1; display: grid; align-content: center; min-height: 36px; padding: 0 10px; font-size: 13px; line-height: 1.35; text-align: center; overflow-wrap: anywhere; }
  .none .name { color: var(--faint); font-weight: 400; }
  .none .art :global(img) { filter: grayscale(1); opacity: .45; }
  .card > .num { font-size: 20px; }
</style>
