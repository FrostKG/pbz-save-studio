import { invoke, isTauri } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";

export async function call<T>(method: string, params: unknown = null): Promise<T> {
  if (isTauri()) return invoke<T>("call", { method, params });
  // Browser development: `cargo run -p pbz-core --features dev --example bridge`
  const res = await fetch("http://127.0.0.1:1421", { method: "POST", body: JSON.stringify({ method, params }) });
  const out = await res.json();
  if ("err" in out) throw out.err;
  return out.ok;
}

const sav = [{ name: "PBZ save", extensions: ["sav"] }];
export const pickSave = (): Promise<string | null> => (isTauri() ? open({ filters: sav }) : Promise.resolve(prompt("save path")));
export const pickFolder = (): Promise<string | null> => (isTauri() ? open({ directory: true }) : Promise.resolve(prompt("folder")));
export const pickTarget = (): Promise<string | null> => (isTauri() ? save({ filters: sav, defaultPath: "PBZSaveGame.sav" }) : Promise.resolve(prompt("save as")));
