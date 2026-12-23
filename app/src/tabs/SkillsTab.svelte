<script lang="ts">
  import { edit, t } from "../lib/state.svelte";
  import Stepper from "../lib/Stepper.svelte";
  import Symbol from "../lib/Symbol.svelte";
  import type { Ability } from "../lib/types";
  let { list, cycle }: { list: Ability[]; cycle: number } = $props();
  const groups = $derived((["HeiShi", "ShaChiHuPo", "MemoryFlower", "RongShuZhiXin"] as const).map((key) => ({ key, nodes: list.filter((a) => a.node.replace(/^(Top|Bottom)/, "").startsWith(key)) })));
  const set = (node: string, value: number) => edit({ type: "set_ability", node, value });
</script>

<div class="row">
  <p class="quiet small">{t("skillsHint", { n: 5 * Math.min(cycle, 6) })} {t("skillsNeed")}</p>
  <button class="main push" onclick={() => edit({ type: "max_abilities" })}><Symbol name="max" size={15} />{t("skillsMax")}</button>
</div>
<div class="groups">
  {#each groups as g}
    <section>
      <h3>{t(g.key)}</h3>
      <div class="path">
        {#each g.nodes.filter((a) => a.max === 1) as a, i}
          <button class="num" aria-pressed={a.value > 0} aria-label="{t(g.key)} {t('step', { n: i + 1 })}" title={t("step", { n: i + 1 })} style:--i={i} onclick={() => set(a.node, a.value > 0 ? 0 : 1)}><span>{i + 1}</span></button>
        {/each}
      </div>
      {#each g.nodes.filter((a) => a.max > 1) as a}
        <div class="final">
          <span>{t("finalNode")}</span>{#if a.value > a.cap}<span class="tag warn">{t("overCap", { n: a.cap })}</span>{/if}
          <input type="range" min="0" max="30" step="1" value={a.value} style:--v="{(a.value / 30) * 100}%" aria-label="{t(g.key)} {t('finalNode')}" oninput={(e) => e.currentTarget.style.setProperty("--v", `${(e.currentTarget.valueAsNumber / 30) * 100}%`)} onchange={(e) => set(a.node, e.currentTarget.valueAsNumber)} />
          <Stepper value={a.value} max={30} label="{t(g.key)} {t('finalNode')}" onset={(v) => set(a.node, v)} />
        </div>
      {/each}
    </section>
  {/each}
</div>

<style>
  .row p { flex: 1 1 320px; max-width: 66ch; }
  .groups { display: grid; grid-template-columns: repeat(auto-fit, minmax(330px, 1fr)); gap: 12px; margin-top: 16px; }
  section { padding: 18px 20px; border: 1px solid var(--line); border-radius: 8px; background: var(--panel); }
  .path { display: flex; margin: 18px 0 14px; }
  .path button { position: relative; flex: 1; min-width: 0; min-height: 44px; padding: 0; border: 0; border-radius: 4px; background: none; font-size: 19px; color: var(--faint); }
  /* Steps hang on one line; a learned step fills its slanted tab. */
  .path button::before { content: ""; position: absolute; left: 0; right: 0; top: 50%; height: 2px; background: var(--line); transition: background-color var(--settle); }
  .path button:first-child::before { left: 50%; }
  .path button:last-child::before { right: 50%; }
  .path span { position: relative; isolation: isolate; display: grid; place-items: center; width: 34px; height: 34px; transition: scale var(--settle); }
  .path span::before { content: ""; position: absolute; z-index: -1; inset: 0; border: 2px solid var(--line); border-radius: 4px; background: var(--panel); transform: skewX(var(--slant)); transition: background-color var(--settle), border-color var(--settle); }
  .path button:hover span { scale: 1.12; }
  .path [aria-pressed="true"] { color: var(--on-cut); }
  .path [aria-pressed="true"]::before { background: var(--cut); }
  .path [aria-pressed="true"] span::before { background: var(--cut); border-color: var(--cut); }
  .final { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 14px; white-space: nowrap; }
  .final .tag { order: 1; }
  .final input[type="range"] { flex: 1; min-width: 60px; }
</style>
