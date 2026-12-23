<script lang="ts">
  import { onMount } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { isTauri } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { call, pickFolder, pickSave } from "./lib/api";
  import Backups from "./lib/Backups.svelte";
  import Changes from "./lib/Changes.svelte";
  import { dictionaries, translation } from "./lib/i18n";
  import { forgetIcons } from "./lib/icons.svelte";
  import Licenses from "./lib/Licenses.svelte";
  import { ms } from "./lib/motion";
  import Rail from "./lib/Rail.svelte";
  import Slots from "./lib/Slots.svelte";
  import { app, language, openSave, run, show, step, t, targets } from "./lib/state.svelte";
  import Symbol from "./lib/Symbol.svelte";
  import Toast from "./lib/Toast.svelte";
  import Version from "./lib/Version.svelte";
  import type { Kind, Status } from "./lib/types";
  import FlowersTab from "./tabs/FlowersTab.svelte";
  import GearTab from "./tabs/GearTab.svelte";
  import ItemsTab from "./tabs/ItemsTab.svelte";
  import SkillsTab from "./tabs/SkillsTab.svelte";
  import TransferTab from "./tabs/TransferTab.svelte";

  const tabs = ["weapon", "phantom", "accessory", "medicine", "skills", "items", "flowers", "transplant"] as const;
  let tab = $state<(typeof tabs)[number]>("weapon");
  const owned = (id: string) => (app.view && id in app.view.gear ? app.view.gear[id as Kind].filter((g) => g.owned).length : null);
  let changes: Changes;
  let backups: Backups;
  let licenses: Licenses;

  onMount(() => run(async () => {
    app.status = await call<Status>("init", { locale: navigator.language });
  }));
  onMount(() => {
    if (!isTauri()) return;
    // Closing the window must not silently drop unsaved edits.
    const off = getCurrentWindow().onCloseRequested(async (e) => { if (app.save?.dirty && !(await confirm(t("discardClose")))) e.preventDefault(); });
    return () => void off.then((stop) => stop());
  });
  // Without a readable game there are no item names, but app text can still be switched.
  const choices = $derived(app.status?.languages.length ? app.status.languages : Object.keys(dictionaries));
  const current = $derived(choices.includes(language()) ? language() : translation(language()));
  $effect(() => { document.documentElement.lang = current; });
  const setLanguage = (value: string) => run(async () => { app.status = await call<Status>("set_language", { value }); if (app.save) await show(app.save); });
  const chooseGame = async () => { const path = await pickFolder(); if (path) await run(async () => { app.status = await call<Status>("set_game", { path }); forgetIcons(); }); };
  const openOther = async () => { const path = await pickSave(); if (path) await openSave(path); };
  const leave = async () => { if (!app.save?.dirty || (await confirm(t("discard")))) { app.save = null; app.view = null; app.status = await call<Status>("status"); } };
  const languageName = (code: string) => { try { return new Intl.DisplayNames([code], { type: "language" }).of(code) ?? code; } catch { return code; } };
  const account = (path: string) => path.split(/[\\/]/).at(-2) ?? path;
  function keys(e: KeyboardEvent) {
    if (!(e.ctrlKey || e.metaKey) || !app.save || (e.target as HTMLElement).matches("input[type=search]") || document.querySelector("dialog[open]")) return;
    const k = e.key.toLowerCase();
    if (k === "z") { e.preventDefault(); step(e.shiftKey ? "redo" : "undo"); }
    else if (k === "y") { e.preventDefault(); step("redo"); }
    else if (k === "s") { e.preventDefault(); if (app.save.dirty) changes.open(); }
  }
</script>

<svelte:window onkeydown={keys} />

{#snippet languages()}
  <label class="tool" title={t("languageHint")}><Symbol name="language" /><span class="sr">{t("language")}</span><select value={current} onchange={(e) => setLanguage(e.currentTarget.value)}>{#each choices as l}<option value={l}>{languageName(l)}</option>{/each}</select></label>
{/snippet}

{#if app.busy}<div class="busy" aria-hidden="true"></div>{/if}
<Toast />

{#if !app.save}
  <main class="start" out:fade={{ duration: ms(120) }}>
    <div class="cover"><div class="mark"><b class="num">PBZ</b><span>Save Studio</span></div></div>
    <div class="door">
      {#if !app.status}
        <p class="quiet">{t("loading")}</p>
      {:else if !app.status.game}
        <h1>{t("noGame")}</h1>
        <p class="quiet">{t("noGameHint")}</p>
        <div class="row"><button class="main" onclick={chooseGame}><Symbol name="folder" />{t("chooseGame")}</button></div>
      {:else}
        <h1>{t("welcome")}</h1>
        <p class="quiet">{t("welcomeHint")}</p>
        <div class="saves">
          {#each app.status.saves as path, i}
            <button class="save" title={path} disabled={app.busy} onclick={() => openSave(path)} in:fly={{ x: 24, delay: ms(90 * i + 120), duration: ms(360) }}>
              <Symbol name="account" size={26} /><span class="who"><b>{t("account")} {account(path)}</b><span class="quiet small path">{path}</span></span><Symbol name="go" />
            </button>
          {/each}
        </div>
        <div class="row">
          {#if app.broken}<button class="main" onclick={() => backups.open(app.broken)}><Symbol name="backups" />{t("restoreBroken")}</button>{/if}
          <button onclick={openOther}><Symbol name="saves" />{t("openOther")}</button>
          <button class="bare" onclick={chooseGame}><Symbol name="game" />{t("chooseGame")}</button>
        </div>
        {#if app.status.warning}<p class="warn small" title={app.status.warning}>{t("namesFailed")}</p>{/if}
      {/if}
      <div class="base">{@render languages()}<Version full /><button class="bare about" onclick={() => licenses.open()}>{t("about")}</button></div>
    </div>
  </main>
{:else}
  <div class="shell" in:fade={{ duration: ms(220) }}>
    <nav>
      <div class="brand"><b class="num">PBZ</b><span class="label">Save Studio</span></div>
      <div class="sections">
        {#each tabs as id}
          <button class="bare" aria-current={tab === id ? "page" : undefined} title={t(id)} onclick={() => (tab = id)}>
            <Symbol name={id} size={22} /><span class="label">{t(id)}</span>{#if owned(id) !== null}<span class="num label count">{owned(id)}</span>{/if}
          </button>
        {/each}
      </div>
      <div class="foot">
        <button class="bare tool" title={t("backups")} onclick={() => backups.open()}><Symbol name="backups" /><span class="label">{t("backups")}</span></button>
        <button class="bare tool" title={t("changeSave")} onclick={leave}><Symbol name="saves" /><span class="label">{t("changeSave")}</span></button>
        {@render languages()}
        <Version />
      </div>
    </nav>

    <main>
      <Slots />
      {#if app.view}
        <header>
          {#key app.active}<Rail cycle={app.view.cycle} days={app.view.days} />{/key}
          {#if targets().length > 1}<p class="small together" transition:fly={{ y: -6, duration: ms(180) }}><Symbol name="link" size={15} />{t("editing", { n: targets().length })}</p>{/if}
          {#if app.status?.warning}<p class="warn small" title={app.status.warning}>{t("namesFailed")}</p>{/if}
        </header>
        {#key tab}
          <div class="body" in:fly={{ y: 14, duration: ms(240) }}>
            {#if tab === "skills"}<SkillsTab list={app.view.abilities} cycle={app.view.cycle} />
            {:else if tab === "items"}<ItemsTab list={app.view.goods} dust={app.view.dust} />
            {:else if tab === "flowers"}<FlowersTab list={app.view.flowers} />
            {:else if tab === "transplant"}<TransferTab />
            {:else}<GearTab kind={tab} list={app.view.gear[tab]} />{/if}
          </div>
        {/key}
      {/if}
      {#if app.save.dirty || app.save.redo}
        <div class="actions" transition:fly={{ y: 80, duration: ms(300) }}>
          <button class="bare square" disabled={!app.save.undo} title="{t('undo')} (Ctrl+Z)" aria-label={t("undo")} onclick={() => step("undo")}><Symbol name="undo" /></button>
          <button class="bare square" disabled={!app.save.redo} title="{t('redo')} (Ctrl+Y)" aria-label={t("redo")} onclick={() => step("redo")}><Symbol name="redo" /></button>
          <span class={{ quiet: !app.save.dirty }}>{app.save.dirty ? t("hasChanges") : t("noChanges")}</span>
          <button class="main" disabled={!app.save.dirty} title="Ctrl+S" onclick={() => changes.open()}><Symbol name="save" size={16} />{t("review")}</button>
        </div>
      {/if}
    </main>
  </div>
{/if}
<Changes bind:this={changes!} />
<Backups bind:this={backups!} />
<Licenses bind:this={licenses!} />

<style>
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .busy { position: fixed; z-index: 20; inset: 0 0 auto; height: 3px; overflow: hidden; opacity: 0; animation: show .1s .25s forwards; }
  .busy::after { content: ""; position: absolute; inset: 0 60% 0 0; background: var(--cut); transform: skewX(-45deg); animation: run 1s infinite cubic-bezier(.5, .1, .4, .9); }
  @keyframes show { to { opacity: 1; } }
  @keyframes run { from { left: -45%; right: 105%; } to { left: 105%; right: -45%; } }

  .start { display: grid; grid-template-columns: minmax(280px, 40%) minmax(0, 1fr); height: 100%; }
  .cover { position: relative; display: grid; align-items: end; padding: 40px; overflow: hidden; color: #1d0a05; }
  .cover::before, .cover::after { content: ""; position: absolute; inset: 0; background: #e5532f; clip-path: polygon(0 0, 100% 0, 62% 100%, 0 100%); animation: draw .7s cubic-bezier(.2, .9, .2, 1) both; }
  .cover::after { background: var(--ink); clip-path: polygon(calc(100% - 9px) 0, 100% 0, 62% 100%, calc(62% - 9px) 100%); animation-delay: .12s; translate: -26px 0; }
  @keyframes draw { from { transform: translateY(-101%); } }
  .mark { position: relative; z-index: 1; display: grid; animation: settle .6s .3s cubic-bezier(.2, .9, .2, 1) both; }
  .mark b { font-size: clamp(96px, 15vw, 190px); font-weight: 900; letter-spacing: -.02em; line-height: .8; margin-left: -.03em; }
  .mark span { margin-top: 14px; font-size: 18px; font-weight: 600; }
  @keyframes settle { from { opacity: 0; transform: translateX(-30px); } }
  .door { display: flex; flex-direction: column; justify-content: center; gap: 12px; padding: 40px 48px 40px 24px; max-width: 640px; overflow: auto; }
  .saves { display: grid; gap: 10px; margin: 14px 0 6px; }
  .save { min-height: 76px; padding: 10px 18px; gap: 16px; text-align: left; border-radius: 8px; }
  .save:hover:not(:disabled) { border-color: var(--cut); }
  .save > :global(span:last-child) { transition: translate var(--settle); }
  .save:hover > :global(span:last-child) { translate: 5px 0; color: var(--cut); }
  .who { flex: 1; min-width: 0; display: grid; }
  .path { direction: rtl; text-align: left; overflow: hidden; text-overflow: ellipsis; }
  .about { min-height: 34px; padding: 0 8px; color: var(--faint); font-size: 13px; }
  .base { display: flex; align-items: center; flex-wrap: wrap; gap: 10px 20px; margin-top: 28px; }

  .shell { display: grid; grid-template-columns: 216px minmax(0, 1fr); height: 100%; }
  nav { display: flex; flex-direction: column; min-height: 0; overflow-y: auto; padding: 18px 12px 14px; background: var(--panel); border-right: 1px solid var(--line); }
  .brand { display: flex; align-items: baseline; gap: 8px; padding: 0 10px 16px; }
  .brand b { font-size: 34px; font-weight: 900; color: var(--cut); }
  .sections { display: grid; gap: 2px; }
  .sections button, .tool { width: 100%; min-height: 42px; padding: 0 12px; justify-content: flex-start; gap: 12px; }
  .sections button { position: relative; isolation: isolate; color: var(--faint); overflow: hidden; }
  .sections button::before { content: ""; position: absolute; z-index: -1; inset: 0; background: var(--ink); transform-origin: left; transform: skewX(var(--slant)) translateX(-115%); inset-inline: -10px; transition: transform var(--settle); }
  .sections button:hover { color: var(--ink); }
  .sections button[aria-current] { color: var(--ground); font-weight: 600; }
  .sections button[aria-current]::before { transform: skewX(var(--slant)); }
  .count { margin-left: auto; font-size: 18px; }
  .foot { margin-top: auto; padding-top: 14px; }
  .tool { display: flex; align-items: center; min-height: 38px; color: var(--faint); }
  .tool:hover { color: var(--ink); }
  .tool select { flex: 1; min-width: 0; min-height: 34px; border-color: transparent; background: none; margin-left: -8px; padding: 0 4px; cursor: pointer; }
  .tool select :global(option) { background: var(--raise); color: var(--ink); }
  .base .tool { width: auto; padding: 0; }
  .foot :global(p) { padding: 8px 12px 0; }

  .shell main { position: relative; display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  header { padding: 4px 24px 12px; border-bottom: 1px solid var(--line); }
  header p { margin-top: 4px; }
  .together { display: flex; align-items: center; gap: 6px; color: var(--cut); font-weight: 600; }
  .body { flex: 1; min-height: 0; overflow: auto; padding: 16px 24px 92px; }
  .body:has(> :global(.gear)) { overflow: hidden; padding: 0; }
  .actions { position: absolute; z-index: 5; bottom: 18px; left: 24px; display: flex; align-items: center; gap: 6px; padding: 8px 8px 8px 10px; border: 1px solid var(--line); border-radius: 10px; background: var(--raise); box-shadow: 0 12px 34px rgb(0 0 0 / .32); }
  .actions span { padding: 0 12px 0 6px; font-weight: 600; }
  @media (max-width: 1000px) {
    .shell { grid-template-columns: 64px minmax(0, 1fr); }
    nav { padding: 14px 8px 10px; }
    nav :global(.label) { display: none; }
    .brand { padding: 0 0 12px; justify-content: center; }
    .brand b { font-size: 26px; }
    .sections button, nav .tool { padding: 0; justify-content: center; }
    nav .tool { position: relative; }
    nav .tool select { position: absolute; inset: 0; width: 100%; opacity: 0; margin: 0; }
    .foot :global(p) { padding: 8px 0 0; justify-content: center; }
    header { padding-inline: 18px; }
  }
  @media (max-height: 680px) { .sections button { min-height: 38px; } .brand { padding-bottom: 6px; } .foot { padding-top: 4px; } .foot .tool { min-height: 32px; } header { padding-block: 0 8px; } }
</style>
