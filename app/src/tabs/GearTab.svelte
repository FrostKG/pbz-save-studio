<script module lang="ts">
  // The chosen item per section, kept while moving between sections.
  const picked = $state<Record<string, string>>({});
</script>

<script lang="ts">
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { Tween } from "svelte/motion";
  import { fly } from "svelte/transition";
  import Gauge from "../lib/Gauge.svelte";
  import Icon from "../lib/Icon.svelte";
  import { ms } from "../lib/motion";
  import { app, edit, t } from "../lib/state.svelte";
  import Stepper from "../lib/Stepper.svelte";
  import Symbol from "../lib/Symbol.svelte";
  import type { Gear, Kind } from "../lib/types";
  let { kind, list }: { kind: Kind; list: Gear[] } = $props();
  let query = $state("");
  const armed = $derived(kind === "weapon" || kind === "phantom");
  const names = $derived(!app.status?.warning);
  const shown = $derived(list.filter((g) => `${g.name ?? ""} ${g.id}`.toLowerCase().includes(query.trim().toLowerCase())));
  const strange = $derived(names && list.some((g) => g.owned && !g.name && !g.equipped));
  const one = $derived(list.find((g) => g.id === picked[kind]) ?? list.find((g) => g.owned) ?? list[0]);
  const level = Tween.of(() => one?.level ?? 0, { duration: () => ms(380), easing: cubicOut });

  const capOf = (g: Gear, rank: number) => (kind === "medicine" ? g.max : g.max - (armed ? 5 : 1) * (6 - Math.min(rank, 6)));
  const set = (g: Gear, level: number, rank: number) => edit({ type: "set_gear", kind, id: g.id, level: Math.max(armed ? 1 : 0, Math.min(level, capOf(g, rank))), rank });

  // A stroke of light crosses the picture when the shown item gets stronger.
  let strokes = $state(0);
  let last = { id: "", level: 0 };
  $effect(() => {
    if (!one) return;
    if (last.id === one.id && one.level > last.level) strokes += 1;
    last = { id: one.id, level: one.level };
  });
</script>

<div class="gear">
  <div class="gallery">
    <div class="row tools">
      <label class="search"><Symbol name="search" size={15} /><input type="search" placeholder={t("search")} aria-label={t("search")} bind:value={query} /></label>
      {#if strange}<button onclick={() => edit({ type: "remove_unreleased" })}><Symbol name="trash" size={15} />{t("removeUnreleased")}</button>{/if}
      <button class="push" disabled={!names} onclick={() => edit({ type: "max_gear", kinds: [kind], add_missing: true })}><Symbol name="plus" size={14} />{t("maxAll")}</button>
      <button class="main" disabled={!names} onclick={() => edit({ type: "max_gear", kinds: [kind], add_missing: false })}><Symbol name="max" size={15} />{t("maxOwned")}</button>
    </div>
    <div class={["tiles", { armed }]}>
      {#each shown as g (g.id)}
        <button class={["tile", { absent: !g.owned, full: g.level >= g.max }]} aria-pressed={g.id === one?.id} onclick={() => (picked[kind] = g.id)} animate:flip={{ duration: ms(220) }}>
          <span class="art"><Icon {kind} id={g.id} />{#if g.equipped}<span class="badge">{t("equipped")}</span>{/if}</span>
          <span class="under"><b title={g.name ?? g.id}>{g.name ?? g.id}</b>{#if g.owned}<span class="num lv">{g.level}</span>{/if}</span>
          {#if g.owned}<Gauge gear={g} {kind} />{:else}<span class="quiet none">{t("notOwned")}</span>{/if}
        </button>
      {:else}<p class="quiet">{t("none")}</p>{/each}
    </div>
  </div>

  <aside>
    {#if one}
      {#key one.id}
        <div class={["hero", { armed, absent: !one.owned }]} in:fly={{ x: 18, duration: ms(240) }}><Icon {kind} id={one.id} />
          {#key strokes}{#if strokes}<i class="stroke"></i>{/if}{/key}
        </div>
      {/key}
      <h2>{one.name ?? one.id}</h2>
      <div class="row tags">
        {#if one.equipped}<span class="tag"><Symbol name="lock" size={12} />{t("equipped")}</span>{/if}
        {#if one.scene}<span class="tag">{t("scene")}</span>{/if}
        {#if !one.name && names}<span class="tag warn">{t("unreleased")}</span>{/if}
        {#if one.tempered === false && !one.scene && one.name}<span class="tag">{t("untempered")}</span>{/if}
        {#if one.owned && one.level > one.cap}<span class="tag warn">{t("overCap", { n: one.cap })}</span>{/if}
      </div>
      {#if one.owned}
        <div class={["level", { full: one.level >= one.max }]}><span class="num">{Math.round(level.current)}</span><span class="num of">/ {one.cap}</span></div>
        <Gauge gear={one} {kind} large />
        <div class="fields">
          <span>{t("level")}</span><Stepper value={one.level} min={armed ? 1 : 0} max={one.cap} label={t("level")} disabled={one.scene} onset={(v) => set(one, v, one.rank)} />
          {#if kind !== "medicine"}<span>{t("rank")}</span><Stepper value={one.rank} max={99} label={t("rank")} disabled={one.scene} onset={(v) => set(one, one.level, v)} />{/if}
        </div>
        {#if kind !== "medicine"}<p class="quiet small">{t("rankHint")}</p>{/if}
        <div class="row">
          <button class="grow" disabled={one.scene || one.level >= one.cap} onclick={() => set(one, one.cap, one.rank)}><Symbol name="max" size={15} />{t("max")}</button>
          <button disabled={one.equipped} title={one.equipped ? t("e_equipped") : ""} onclick={() => edit({ type: "remove_gear", kind, id: one.id })}><Symbol name="trash" size={15} />{t("remove")}</button>
        </div>
      {:else}
        <button class="main" onclick={() => edit({ type: "add_gear", kind, id: one.id })}><Symbol name="plus" size={15} />{t("add")}</button>
      {/if}
      {#if one.description}<p class="about quiet small">{one.description}</p>{/if}
    {:else}<p class="quiet">{t("pickItem")}</p>{/if}
  </aside>
</div>

<style>
  .gear { display: grid; grid-template-columns: minmax(0, 1fr) 344px; height: 100%; }
  .gallery { overflow: auto; padding: 0 24px 92px; }
  .tools { position: sticky; top: 0; z-index: 2; margin: 0 -24px; padding: 14px 24px 12px; background: var(--ground); }
  .search { flex: 1 1 120px; max-width: 235px; }
  .search input { width: 100%; min-width: 0; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(164px, 1fr)); gap: 12px; }
  .tiles.armed { grid-template-columns: repeat(auto-fill, minmax(188px, 1fr)); }
  .tile { display: flex; flex-direction: column; align-items: stretch; justify-content: flex-start; gap: 0; padding: 0 0 10px; text-align: left; border-radius: 8px; background: var(--panel); overflow: hidden; }
  .tile :global(.gauge) { margin: 0 10px; }
  .tile :global(img) { transition: scale var(--settle); }
  .tile:hover :global(img) { scale: 1.07; }
  .tile[aria-pressed="true"] { border-color: var(--cut); box-shadow: 0 0 0 1px var(--cut); background: var(--raise); }
  .art { position: relative; aspect-ratio: 1; }
  .art > :global(.plate) { position: absolute; inset: 0; }
  .armed .art { aspect-ratio: 1.55; }
  .badge { position: absolute; left: 0; bottom: 0; padding: 1px 16px 1px 9px; font-size: 11.5px; background: #ece8e1; color: #1a1d20; clip-path: polygon(0 0, 100% 0, calc(100% - 8px) 100%, 0 100%); }
  .under { display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 36px; padding: 0 10px; }
  .under b { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; white-space: normal; overflow-wrap: anywhere; font-size: 13px; line-height: 1.3; }
  .tiles:not(.armed) .under { min-height: 46px; }
  .lv { font-size: 21px; }
  .full .lv, .level.full { color: var(--brass); }
  .absent :global(img) { filter: grayscale(1); opacity: .42; }
  .tile.absent b { font-weight: 400; color: var(--faint); }
  .none { padding: 0 10px; font-size: 12px; line-height: 1; }

  aside { display: flex; flex-direction: column; gap: 12px; overflow: auto; --pad: 20px; padding: 0 var(--pad) 24px; background: var(--panel); border-left: 1px solid var(--line); }
  aside > :global(*) { flex: none; }
  /* The picture fills the panel from edge to edge. */
  .hero { position: relative; aspect-ratio: 1.15; margin: 0 calc(-1 * var(--pad)) 4px; overflow: hidden; }
  .hero > :global(.plate) { position: absolute; inset: 0; }
  .hero.armed { aspect-ratio: 1.4; }
  .stroke { position: absolute; inset: -10% auto -10% 0; width: 34%; background: linear-gradient(90deg, transparent, rgb(255 236 214 / .75) 48%, #fff 50%, transparent 53%); opacity: 0; animation: stroke .55s cubic-bezier(.5, 0, .2, 1); }
  @keyframes stroke { from { transform: translateX(-110%) skewX(-28deg); opacity: 1; } to { transform: translateX(330%) skewX(-28deg); opacity: 1; } }
  .tags:empty { display: none; }
  .level { display: flex; align-items: baseline; gap: 8px; transition: color var(--settle); }
  .level .num:first-child { font-size: 64px; }
  .of { font-size: 26px; color: var(--faint); }
  .fields { display: grid; grid-template-columns: 1fr auto; align-items: center; gap: 8px; margin-top: 4px; }
  .grow { flex: 1; }
  .about { border-top: 1px solid var(--line); padding-top: 12px; white-space: pre-line; }
  @media (max-width: 1000px) {
    .gear { grid-template-columns: minmax(0, 1fr) 272px; }
    .gallery { padding-inline: 18px; }
    .tools { margin-inline: -18px; padding-inline: 18px; }
    .tools button { padding-inline: 11px; }
    .tools button > :global(span) { display: none; }
    .tiles { grid-template-columns: repeat(auto-fill, minmax(140px, 1fr)); }
    .tiles.armed { grid-template-columns: repeat(auto-fill, minmax(148px, 1fr)); }
    aside { --pad: 14px; }
  }
</style>
