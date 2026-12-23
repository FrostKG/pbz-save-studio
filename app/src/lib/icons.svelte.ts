import { call } from "./api";
import type { Kind } from "./types";

export type IconKind = Kind | "goods";

/** `data:` URLs by `kind/id`, filled as rows scroll into view. */
export const icons = $state<Record<string, string>>({});
const asked = new Set<string>();
let queue: Partial<Record<IconKind, string[]>> = {};

export function want(kind: IconKind, id: string) {
  const key = `${kind}/${id}`;
  if (asked.has(key)) return;
  asked.add(key);
  if (!Object.keys(queue).length) setTimeout(flush, 30);
  (queue[kind] ??= []).push(id);
}

async function flush() {
  const batch = queue;
  queue = {};
  for (const [kind, ids] of Object.entries(batch)) {
    try {
      const found = await call<Record<string, string>>("icons", { kind, ids });
      for (const [id, url] of Object.entries(found)) icons[`${kind}/${id}`] = url;
    } catch {
      // A missing picture must never block editing; ask again next time.
      for (const id of ids) asked.delete(`${kind}/${id}`);
    }
  }
}

export function forgetIcons() {
  asked.clear();
  for (const key of Object.keys(icons)) delete icons[key];
}
