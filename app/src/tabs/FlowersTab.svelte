<script lang="ts">
  import { edit, t } from "../lib/state.svelte";
  import Symbol from "../lib/Symbol.svelte";
  import type { Flower } from "../lib/types";
  let { list }: { list: Flower[] } = $props();
  const done = $derived(list.filter((f) => f.complete).length);
  const full = $derived(list.every((f) => f.complete && f.petals.every((p) => p.owned)));
</script>

<div class="row">
  <p>{t("flowersHint", { n: done })} <span class="quiet">{full ? "" : t("flowersRisk")}</span></p>
  <button class="main push" disabled={full} onclick={() => edit({ type: "complete_flowers" })}><Symbol name="flowers" />{t("flowersFill")}</button>
</div>
<ul>
  {#each list as f, n (f.id)}
    <li class={{ complete: f.complete }}>
      <svg viewBox="-12 -12 24 24" aria-hidden="true" style:--turn="{n * 40}ms">
        {#each f.petals as p, i}<g transform="rotate({i * 60})"><path class="bed" d="M0-1.6C3.6-4.6 3.2-8.6 0-11.4C-3.2-8.6-3.6-4.6 0-1.6Z" /><path class={["petal", { on: p.owned }]} style:--i={i} d="M0-1.6C3.6-4.6 3.2-8.6 0-11.4C-3.2-8.6-3.6-4.6 0-1.6Z" /></g>{/each}
        <circle r="1.5" />
      </svg>
      <b>{f.name ?? f.id}</b>
      <p class="quiet small">{f.petals.filter((p) => !p.owned).map((p) => p.name ?? p.id).join(", ") || `${f.petals.length}/6`}</p>
    </li>
  {/each}
</ul>

<style>
  .row p { flex: 1 1 320px; max-width: 70ch; }
  ul { list-style: none; padding: 0; margin: 18px 0 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(172px, 1fr)); gap: 12px; }
  li { display: grid; justify-items: center; align-content: start; gap: 4px; padding: 18px 12px; text-align: center; border: 1px solid var(--line); border-radius: 8px; background: var(--panel); }
  svg { width: 104px; height: 104px; margin-bottom: 8px; transition: rotate .9s cubic-bezier(.2, .9, .2, 1); }
  li:hover svg { rotate: 60deg; }
  .bed { fill: none; stroke: var(--line); stroke-width: .5; }
  .petal { fill: var(--cut); scale: 0; animation: none; transition: scale .5s cubic-bezier(.3, 1.4, .5, 1); transition-delay: calc(var(--i) * 45ms + var(--turn)); }
  .petal.on { scale: 1; }
  .complete .petal { fill: var(--brass); }
  @starting-style { .petal.on { scale: 0; } }
  circle { fill: var(--panel); stroke: var(--faint); stroke-width: .5; }
</style>
