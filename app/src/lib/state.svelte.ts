import { call } from "./api";
import { dictionaries, type Key } from "./i18n";
import type { Op, SaveView, SlotInfo, SlotView, Status } from "./types";

export const app = $state({
  status: null as Status | null,
  save: null as SaveView | null,
  active: -1,
  also: [] as number[],
  view: null as SlotView | null,
  busy: false,
  notice: null as { text: string; bad: boolean } | null,
  /** A save that would not open, so its backups can still be offered. */
  broken: null as string | null,
});

/** The one language setting. Item names use it as is; app text exists in Korean and English. */
export const language = () => app.status?.language || navigator.language;
const text = () => dictionaries[language().toLowerCase().startsWith("ko") ? "ko" : "en"];

export function t(key: Key, vars: Record<string, string | number> = {}): string {
  return Object.entries(vars).reduce((s, [k, v]) => s.replace(`{${k}}`, String(v)), text()[key]);
}
export const has = (key: string): key is Key => key in dictionaries.ko;

function explain(e: unknown): string {
  const text = String(e);
  const key = `e_${text.slice(1)}`;
  return text.startsWith("@") && has(key) ? t(key) : `${t("e_other")}: ${text}`;
}

/** Runs one request at a time and reports failures in the notice bar. */
export async function run(work: () => Promise<void>): Promise<boolean> {
  if (app.busy) return false;
  app.busy = true;
  app.notice = null;
  try { await work(); return true; }
  catch (e) { app.notice = { text: explain(e), bad: true }; return false; }
  finally { app.busy = false; }
}

export const targets = () => [app.active, ...app.also.filter((i) => i !== app.active)];

export async function show(save: SaveView, slot = app.active) {
  app.save = save;
  const found = save.slots.find((s) => s.index === slot) ?? save.slots.find((s) => s.current) ?? save.slots[0];
  app.active = found?.index ?? -1;
  app.view = found ? await call<SlotView>("slot", { index: found.index }) : null;
}
export const edit = (...ops: Op[]) => run(async () => show(await call<SaveView>("edit", { slots: targets(), ops })));
export const step = (method: "undo" | "redo") => run(async () => show(await call<SaveView>(method)));
export async function openSave(path: string) {
  if (app.busy) return;
  app.broken = null;
  if (!(await run(async () => { const s = await call<SaveView>("open", { path }); app.also = []; await show(s, -1); }))) app.broken = path;
}

export function slotName(s: Pick<SlotInfo, "name">): string {
  const n = s.name.match(/\d+$/)?.[0] ?? "";
  if (s.name.startsWith("AutoSave")) return t("auto", { n });
  if (s.name.startsWith("ManualSave")) return t("manual", { n });
  if (s.name.startsWith("EndingReturn")) return t("ending");
  if (s.name.startsWith("NightmareRun")) return t("nightmare", { n: Number(n) + 1 });
  if (s.name.startsWith("NightmareCycleStart")) return t("nightmareStart");
  return s.name || t("unnamed");
}
export const slotTime = (s: SlotInfo) => { const [d, h] = s.time.split("-"); return `${d ?? ""} ${(h ?? "").replaceAll(".", ":").slice(0, 5)}`; };
