<script lang="ts">
  import { app, run, show, slotName, slotTime, t, targets } from "./state.svelte";
  import Symbol from "./Symbol.svelte";
  const toggle = (i: number) => { app.also = app.also.includes(i) ? app.also.filter((x) => x !== i) : [...app.also, i]; };
</script>

<div class="slots" role="group" aria-label={t("slots")}>
  {#each app.save!.slots as s (s.index)}
    {@const active = s.index === app.active}
    {@const also = !active && targets().includes(s.index)}
    <div class={["slot", { active, also }]}>
      <button class="pick" aria-current={active} onclick={() => run(() => show(app.save!, s.index))}>
        <span class="num" title={t("nth", { n: s.cycle + 1 })}>{s.cycle + 1}</span>
        <span class="text">
          <span class="line"><b class="clip">{slotName(s)}</b>{#if s.changed}<i class="dot" title={t("edited")}></i>{/if}</span>
          <span class="quiet small clip">{slotTime(s)}</span>
          <span class="small clip"><span class="quiet">{(s.play_seconds / 3600).toFixed(1)}{t("hours")}</span> <span class="mark">{[s.current && t("continueSlot"), s.finished && t("cleared")].filter(Boolean).join(", ")}</span></span>
        </span>
      </button>
      {#if !active}<button class="link bare" aria-pressed={also} aria-label="{slotName(s)} {t('together')}" title={t("togetherHint")} onclick={() => toggle(s.index)}><Symbol name="link" size={15} /></button>{/if}
    </div>
  {/each}
</div>

<style>
  .slots { display: flex; gap: 8px; overflow-x: auto; padding: 14px 24px 12px; flex: none; }
  .slot { position: relative; flex: 1 0 206px; max-width: 290px; border: 1px solid var(--line); border-radius: 8px; background: var(--panel); overflow: hidden; transition: border-color var(--quick), background-color var(--quick); }
  .slot:hover { border-color: var(--faint); }
  .slot.active { background: var(--raise); border-color: var(--cut); }
  .slot.also { border-color: var(--cut); border-style: dashed; }
  .pick { width: 100%; height: 100%; min-height: 68px; padding: 8px 8px 8px 0; gap: 14px; justify-content: flex-start; border: 0; border-radius: 0; background: none; text-align: left; }
  .pick:active:not(:disabled) { transform: none; }
  .pick:focus-visible { outline-offset: -3px; }
  .num { align-self: stretch; display: grid; place-items: center; width: 58px; margin: -8px 0; font-size: 34px; color: var(--faint); position: relative; isolation: isolate; transition: color var(--quick); }
  .num::before { content: ""; position: absolute; z-index: -1; inset: 0 4px 0 -20px; background: var(--ground); transform: skewX(var(--slant)); transition: background-color var(--settle); }
  .active .num { color: var(--on-cut); }
  .active .num::before { background: var(--cut); }
  .text { flex: 1; min-width: 0; display: grid; line-height: 1.4; }
  .line { display: flex; align-items: center; gap: 6px; min-width: 0; padding-right: 30px; }
  .mark { margin-left: 6px; color: var(--brass); }
  .dot { flex: none; width: 7px; height: 7px; background: var(--cut); transform: skewX(var(--slant)); animation: pop .3s cubic-bezier(.3, 1.8, .5, 1); }
  @keyframes pop { from { scale: 0; } }
  .link { position: absolute; top: 5px; right: 5px; width: 30px; min-height: 30px; padding: 0; color: var(--faint); }
  .link[aria-pressed="true"] { background: var(--cut); color: var(--on-cut); }
  @media (max-width: 1000px) { .pick { gap: 8px; } .num { width: 52px; } }
  @media (max-height: 680px) { .slots { padding-block: 10px 8px; } .pick { min-height: 58px; } }
</style>
