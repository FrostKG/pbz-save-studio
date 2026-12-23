<script lang="ts">
  import Symbol from "./Symbol.svelte";
  import { t } from "./state.svelte";
  let { value, min = 0, max, label, onset, disabled = false, wide = false }: { value: number; min?: number; max: number; label: string; onset: (v: number) => Promise<unknown>; disabled?: boolean; wide?: boolean } = $props();
  let box: HTMLInputElement;
  async function commit(v: number) {
    const next = Math.max(min, Math.min(max, v));
    if (Number.isInteger(next) && next !== value) await onset(next);
    // A refused or clamped entry must not stay on screen.
    if (box) box.value = String(value);
  }
</script>

<span class={["stepper", { disabled }]}>
  <button class="bare" aria-label="{label} {t('less')}" disabled={disabled || value <= min} onclick={() => commit(value - 1)}><Symbol name="minus" size={13} /></button>
  <input bind:this={box} class={{ wide }} type="number" {min} {max} {value} {disabled} aria-label={label} onchange={(e) => commit(e.currentTarget.valueAsNumber)} />
  <button class="bare" aria-label="{label} {t('more')}" disabled={disabled || value >= max} onclick={() => commit(value + 1)}><Symbol name="plus" size={13} /></button>
</span>

<style>
  .stepper { flex: none; display: inline-flex; border: 1px solid var(--line); border-radius: 6px; background: var(--raise); transition: border-color var(--quick); }
  .stepper:hover:not(.disabled) { border-color: var(--faint); }
  button { width: 32px; min-height: 34px; padding: 0; }
  input[type="number"] { width: 48px; min-height: 34px; padding: 0; border: 0; background: none; text-align: center; }
  input.wide { width: 104px; }
  .disabled { opacity: .55; }
</style>
