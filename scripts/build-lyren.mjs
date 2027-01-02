#!/usr/bin/env node
// Build the Lyren core Wasm module (`build/lyren_worker.{wasm,js,d.ts}`).
import { spawnSync } from "node:child_process";
import { mkdir } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const buildDir = path.join(root, "build");
const entry = path.join(root, "app", "worker.lyr");
const outWasm = path.join(buildDir, "lyren_worker.wasm");

const LYREN_FLAKE =
  "tarball+https://github.com/lyren-lang/lyren/archive/main.tar.gz?narHash=sha256-oywC8G2jkr26/9gw3AE4Ms6pSHeQDUpcoE28So/nRNM%3D";

await mkdir(buildDir, { recursive: true });

const args = ["build", "--wasm-core", "--js", entry, "--out", outWasm];
let result = spawnSync("lyr", args, { cwd: root, stdio: "inherit" });

if (result.error?.code === "ENOENT") {
  result = spawnSync("nix", ["run", LYREN_FLAKE, "--", ...args], {
    cwd: root,
    stdio: "inherit",
  });
}

if (result.error) {
  console.error(`build-lyren: ${result.error.message}`);
  process.exit(1);
}
if (result.status !== 0) {
  process.exit(result.status ?? 1);
}
