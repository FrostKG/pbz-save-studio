// Builds the program for publishing: licence texts included, no paths from this computer.
import { execSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const app = dirname(dirname(fileURLToPath(import.meta.url)));
const run = (command, env = {}) => execSync(command, { cwd: app, stdio: "inherit", env: { ...process.env, ...env } });
run("node scripts/licenses.mjs");
run("npm run check");
// Panic messages carry source paths, and those start with the user's folder.
const hide = [[process.env.CARGO_HOME ?? join(homedir(), ".cargo"), "cargo"], [dirname(app), "src"], [homedir(), "home"]];
run("npm run tauri build", { CARGO_ENCODED_RUSTFLAGS: hide.reverse().map(([from, to]) => `--remap-path-prefix=${from}=${to}`).join("\x1f") });

const file = join(app, "../target/release/PBZ-Save-Studio.exe");
const bytes = readFileSync(file);
for (const text of [homedir(), homedir().replaceAll("\\", "/")]) {
  if (bytes.includes(text) || bytes.includes(Buffer.from(text, "utf16le"))) throw new Error("the program contains a path from this computer");
}
console.log(`\n${file}\nSHA-256 ${createHash("sha256").update(bytes).digest("hex")}`);
