<script lang="ts">
  import type { Gear, Kind } from "./types";
  let { gear, kind, large = false }: { gear: Gear; kind: Kind; large?: boolean } = $props();
  // Weapons: the base 30 levels, then six notches of 5. Others: one notch per level.
  const armed = $derived(kind === "weapon" || kind === "phantom");
  const base = $derived(armed ? 30 : 1);
  const notches = $derived(armed ? [30, 35, 40, 45, 50, 55, 60] : Array.from({ length: gear.max }, (_, i) => i + 1));
  const size = $derived(armed ? 5 : 1);
  const fill = (top: number, first: boolean) => {
    const width = first ? base : size;
    return Math.max(0, Math.min(1, (gear.level - (top - width)) / width)) * 100;
  };
</script>

<span class={["gauge", { large, full: gear.level >= gear.max }]} aria-hidden="true">
  {#each notches as top, i}
    <i class={{ first: armed && i === 0, shut: top > gear.cap }} style:--fill="{fill(top, i === 0)}%" style:transition-delay="{i * 30}ms"></i>
  {/each}
</span>

<style>
  .gauge { display: flex; gap: 2px; height: 5px; padding: 0 2px; --tone: var(--cut); }
  .gauge.large { height: 14px; gap: 4px; padding: 0 3px; }
  .full { --tone: var(--brass); }
  i { flex: 1; transform: skewX(var(--slant)); border-radius: 1px; background: linear-gradient(90deg, var(--tone) var(--fill), color-mix(in srgb, var(--ink) 20%, transparent) 0); transition: --fill .3s ease-out; }
  i.first { flex: 3; }
  /* Levels this item cannot reach yet are only outlined. */
  i.shut { background: linear-gradient(90deg, var(--brass) var(--fill), transparent 0); box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--ink) 20%, transparent); }
</style>
