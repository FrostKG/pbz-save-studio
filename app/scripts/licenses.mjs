// Collects the licence texts of everything that ends up in the program into src/licenses.txt.
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const app = dirname(dirname(fileURLToPath(import.meta.url)));
const root = dirname(app);
const read = (file) => readFileSync(file, "utf8").replaceAll("\r\n", "\n").trim();
const texts = (dir) => readdirSync(dir, { withFileTypes: true })
  .filter((f) => f.isFile() && /^(licen[cs]e|copying|copyright|notice|unlicense)/i.test(f.name) && !f.name.endsWith(".spdx")).map((f) => read(join(dir, f.name)));

const meta = JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc"], { cwd: root, maxBuffer: 1 << 28 }));
const packages = new Map(meta.packages.map((p) => [p.id, p]));
const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
const used = new Set();
const visit = (id) => {
  if (used.has(id)) return;
  used.add(id);
  for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null)) visit(d.pkg);
};
visit(meta.packages.find((p) => p.name === "pbz-save-studio").id);
const crates = [...used].map((id) => packages.get(id)).filter((p) => p.source)
  .map((p) => ({ name: `${p.name} ${p.version}`, license: p.license, source: p.repository, dir: dirname(p.manifest_path) }));

const npm = ["svelte", "@tauri-apps/api", "@tauri-apps/plugin-dialog", "@phosphor-icons/core", "@fontsource/ibm-plex-sans-kr", "@fontsource-variable/sofia-sans-extra-condensed"].map((name) => {
  const dir = join(app, "node_modules", name);
  const p = JSON.parse(read(join(dir, "package.json")));
  return { name: `${name} ${p.version}`, license: p.license, source: p.repository?.url ?? p.repository, dir };
});

const all = [...npm, ...crates].sort((a, b) => a.name.localeCompare(b.name, "en"));
const byText = new Map();
for (const p of all) for (const text of existsSync(p.dir) ? texts(p.dir) : []) byText.set(text, [...(byText.get(text) ?? []), p.name]);

const line = "=".repeat(72);
writeFileSync(join(app, "src/licenses.txt"), [
  "PBZ Save Studio", read(join(root, "LICENSE")), line, read(join(root, "THIRD_PARTY.md")), line,
  "All components: licence and source", all.map((p) => `${p.name}: ${p.license}${p.source ? `, ${p.source}` : ""}`).join("\n"),
  ...[...byText].flatMap(([text, names]) => [line, names.join(", "), text]),
].join("\n\n") + "\n");
console.log(`${all.length} components, ${byText.size} licence texts`);
