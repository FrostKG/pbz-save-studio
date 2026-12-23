<script lang="ts">
  import { slide } from "svelte/transition";
  import { ms } from "./motion";
  import { edit, t } from "./state.svelte";
  import Stepper from "./Stepper.svelte";
  import Symbol from "./Symbol.svelte";
  let { cycle, days }: { cycle: number; days: number | null } = $props();
  const marks = $derived(Array.from({ length: Math.max(12, cycle + 2) }, (_, i) => i));
  let previous = $state<number | null>(null);
  const lowered = $derived(previous !== null && cycle < previous);
  async function set(value: number) {
    if (!Number.isInteger(value) || value === cycle) return;
    const from = cycle;
    if (await edit({ type: "set_cycle", value })) previous = from;
  }
  let track: HTMLElement;
  $effect(() => { track.children[cycle + 1]?.scrollIntoView({ block: "nearest", inline: "nearest" }); });
</script>

<div class="cycle">
  <div class="title"><h3>{t("cycle")}</h3>{#if days !== null}<span class="quiet small">{t("daysLeft", { n: days })}</span>{/if}</div>
  <div class="track" bind:this={track} role="group" aria-label={t("cycle")} style:--n={marks.length} style:--at={cycle}>
    <i class="blade" aria-hidden="true"></i>
    {#each marks as m}
      <button class={["num", { past: m < cycle, here: m === cycle }]} aria-pressed={m === cycle} title={t("nth", { n: m + 1 })} onclick={() => set(m)}>{m + 1}</button>
    {/each}
  </div>
  <Stepper value={cycle + 1} min={1} max={100} label={t("cycleOther")} onset={(v) => set(v - 1)} />
</div>
{#if lowered}<p class="warn small note" transition:slide={{ duration: ms(200) }}><Symbol name="warning" size={15} />{t("cycleLower")}</p>
{:else}<p class="quiet small note hint">{t("cycleHint")}</p>{/if}

<style>
  .cycle { display: flex; align-items: center; gap: 20px; }
  .title { flex: none; display: grid; }
  .track { position: relative; flex: 1; display: grid; grid-template-columns: repeat(var(--n), minmax(30px, 1fr)); overflow-x: auto; overflow-y: hidden; padding: 2px 6px; }
  .track::before { content: ""; position: absolute; }
  .track button { grid-row: 1; min-height: 38px; padding: 0; border: 0; border-radius: 4px; background: none; font-size: 20px; color: var(--faint); position: relative; }
  .track button.past { color: var(--ink); }
  .track button.here { color: var(--on-cut); font-size: 25px; transition: color .2s .08s, font-size var(--settle); }
  .track button:hover:not(.here) { background: color-mix(in srgb, var(--ink) 9%, transparent); }
  /* One slanted blade slides between playthroughs. */
  .blade { grid-row: 1; grid-column: 1; margin: 0 3px; border-radius: 3px; background: var(--cut); transform: translateX(calc(var(--at) * (100% + 6px))) skewX(var(--slant)); transition: transform .42s cubic-bezier(.3, 1.3, .5, 1); }
  .track button:nth-of-type(1) { grid-column: 1; }
  .note { display: flex; align-items: center; gap: 6px; margin-top: 4px; }
  @media (max-height: 680px) { .hint { display: none; } }
</style>
