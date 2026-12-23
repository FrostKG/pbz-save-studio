<script lang="ts">
  import { icons, want, type IconKind } from "./icons.svelte";
  let { kind, id }: { kind: IconKind; id: string } = $props();
  const src = $derived(icons[`${kind}/${id}`]);

  function visible(node: HTMLElement) {
    const seen = new IntersectionObserver((entries) => { if (entries.some((e) => e.isIntersecting)) want(kind, id); }, { rootMargin: "200px" });
    seen.observe(node);
    return () => seen.disconnect();
  }
</script>

<!-- The game draws these for dark screens, so the plate stays dark in both themes. -->
<span class={["plate", { blade: (kind === "weapon" || kind === "phantom") && src?.startsWith("data:image/png;edge=left") }]} aria-hidden="true" {@attach visible}>{#if src}<img {src} alt="" />{/if}</span>

<style>
  .plate { display: block; width: 100%; height: 100%; padding: 3.5%; background: var(--plate); overflow: hidden; }
  /* Pictures of long weapons run off their left edge, so they start at the edge of the plate. */
  .blade { padding: 2% 3% 2% 0; }
  .blade img { object-position: left; }
  img { display: block; width: 100%; height: 100%; object-fit: contain; animation: arrive .3s ease-out; }
  @keyframes arrive { from { opacity: 0; scale: .94; } }
</style>
