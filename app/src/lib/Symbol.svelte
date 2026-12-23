<script module lang="ts">
  // Phosphor icons (MIT). Only the files named here end up in the app.
  import accessory from "@phosphor-icons/core/duotone/diamond-duotone.svg?raw";
  import flowers from "@phosphor-icons/core/duotone/flower-lotus-duotone.svg?raw";
  import items from "@phosphor-icons/core/duotone/cube-duotone.svg?raw";
  import medicine from "@phosphor-icons/core/duotone/flask-duotone.svg?raw";
  import phantom from "@phosphor-icons/core/duotone/axe-duotone.svg?raw";
  import skills from "@phosphor-icons/core/duotone/tree-structure-duotone.svg?raw";
  import transplant from "@phosphor-icons/core/duotone/swap-duotone.svg?raw";
  import weapon from "@phosphor-icons/core/duotone/sword-duotone.svg?raw";
  import account from "@phosphor-icons/core/bold/user-circle-bold.svg?raw";
  import backups from "@phosphor-icons/core/bold/clock-counter-clockwise-bold.svg?raw";
  import check from "@phosphor-icons/core/bold/check-bold.svg?raw";
  import close from "@phosphor-icons/core/bold/x-bold.svg?raw";
  import copy from "@phosphor-icons/core/bold/export-bold.svg?raw";
  import folder from "@phosphor-icons/core/bold/folder-open-bold.svg?raw";
  import game from "@phosphor-icons/core/bold/game-controller-bold.svg?raw";
  import go from "@phosphor-icons/core/bold/caret-right-bold.svg?raw";
  import language from "@phosphor-icons/core/bold/translate-bold.svg?raw";
  import link from "@phosphor-icons/core/bold/link-simple-bold.svg?raw";
  import lock from "@phosphor-icons/core/bold/lock-simple-bold.svg?raw";
  import max from "@phosphor-icons/core/bold/caret-double-up-bold.svg?raw";
  import minus from "@phosphor-icons/core/bold/minus-bold.svg?raw";
  import plus from "@phosphor-icons/core/bold/plus-bold.svg?raw";
  import redo from "@phosphor-icons/core/bold/arrow-u-up-right-bold.svg?raw";
  import save from "@phosphor-icons/core/bold/floppy-disk-bold.svg?raw";
  import saves from "@phosphor-icons/core/bold/files-bold.svg?raw";
  import search from "@phosphor-icons/core/bold/magnifying-glass-bold.svg?raw";
  import trash from "@phosphor-icons/core/bold/trash-bold.svg?raw";
  import undo from "@phosphor-icons/core/bold/arrow-u-up-left-bold.svg?raw";
  import verified from "@phosphor-icons/core/bold/seal-check-bold.svg?raw";
  import warning from "@phosphor-icons/core/bold/warning-bold.svg?raw";
  const all = { accessory, flowers, items, medicine, phantom, skills, transplant, weapon, account, backups, check, close, copy, folder, game, go, language, link, lock, max, minus, plus, redo, save, saves, search, trash, undo, verified, warning };
  export type SymbolName = keyof typeof all;
</script>

<script lang="ts">
  let { name, size = 18 }: { name: SymbolName; size?: number } = $props();
</script>

<span style:--size="{size}px" aria-hidden="true">{@html all[name]}</span>

<style>
  span { flex: none; display: grid; width: var(--size); height: var(--size); }
  span :global(svg) { width: 100%; height: 100%; }
</style>
