<script lang="ts">
  import { fly } from "svelte/transition";
  import { ms } from "./motion";
  import { app, t } from "./state.svelte";
  import Symbol from "./Symbol.svelte";
  // Good news leaves by itself; problems stay until dismissed.
  $effect(() => {
    const shown = app.notice;
    if (!shown || shown.bad) return;
    const timer = setTimeout(() => { if (app.notice === shown) app.notice = null; }, 5000);
    return () => clearTimeout(timer);
  });
</script>

<div class="place" role="status">
  {#if app.notice}
    <div class={["toast", { bad: app.notice.bad }]} transition:fly={{ y: -24, duration: ms(260) }}>
      <span class="mark"><Symbol name={app.notice.bad ? "warning" : "check"} size={16} /></span>
      <span class="text">{app.notice.text}</span>
      <button class="bare square" aria-label={t("cancel")} onclick={() => (app.notice = null)}><Symbol name="close" size={14} /></button>
    </div>
  {/if}
</div>

<style>
  .place { position: fixed; z-index: 10; top: 16px; right: 20px; max-width: min(480px, calc(100vw - 40px)); }
  .toast { display: flex; align-items: center; gap: 12px; padding: 6px 6px 6px 0; border: 1px solid var(--line); border-radius: 8px; background: var(--raise); box-shadow: 0 10px 30px rgb(0 0 0 / .28); overflow: hidden; }
  .text { flex: 1; padding: 4px 0; overflow-wrap: anywhere; }
  .mark { align-self: stretch; display: grid; place-items: center; width: 46px; margin: -6px 0; background: var(--brass); color: light-dark(#fff, #1b1405); clip-path: polygon(0 0, 100% 0, calc(100% - 12px) 100%, 0 100%); padding-right: 8px; }
  .bad .mark { background: var(--cut); color: var(--on-cut); }
</style>
