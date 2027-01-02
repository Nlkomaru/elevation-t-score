#!/usr/bin/env node
// Build the Lyren Wasm module and package the ES Module Worker into a
// Cloudflare Build Output tree (`.cloudflare/output/v1`) for `cf deploy --prebuilt`.
import { spawnSync } from "node:child_process";
import { copyFile, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const buildDir = path.join(root, "build");
const outputRoot = path.join(root, ".cloudflare", "output");
const versionDir = path.join(outputRoot, "v1");
const workerDir = path.join(versionDir, "workers", "default");
const bundleDir = path.join(workerDir, "bundle");

const WORKER_NAME = "national-universities";
const COMPATIBILITY_DATE = "2026-07-30";
const CUSTOM_DOMAIN = "nat.univ.nikomaru.dev";

await rm(outputRoot, { recursive: true, force: true });

// 1. Compile Lyren Wasm module.
const lyrenBuild = spawnSync(process.execPath, [path.join(root, "scripts", "build-lyren.mjs")], {
  cwd: root,
  stdio: "inherit",
});
if (lyrenBuild.status !== 0) process.exit(lyrenBuild.status ?? 1);

// 2. Assemble bundle directory.
await mkdir(path.join(bundleDir, "src", "data"), { recursive: true });

const esmFiles = [
  ["src/index.mjs", "src/index.mjs"],
  ["src/model.mjs", "src/model.mjs"],
  ["src/router.mjs", "src/router.mjs"],
  ["src/chart.mjs", "src/chart.mjs"],
  ["build/lyren_worker.js", "src/lyren_worker.js"],
];

// Wrap JSON datasets as ESM modules so Workers never depend on `type: "data"`
// ArrayBuffer bindings or `with { type: "json" }` import attributes.
const jsonDataModules = [
  ["national-universities.json", "src/data/national-universities.mjs"],
  ["precipitation-2026.json", "src/data/precipitation-2026.mjs"],
  ["land-area-2026.json", "src/data/land-area-2026.mjs"],
  ["coastline-distance.json", "src/data/coastline-distance.mjs"],
  ["satellite-campuses.json", "src/data/satellite-campuses.mjs"],
  ["src/openapi.json", "src/data/openapi.mjs"],
];

const modules = {};

for (const [src, dest] of esmFiles) {
  await copyFile(path.join(root, src), path.join(bundleDir, dest));
  modules[dest] = { type: "esm" };
}
for (const [src, dest] of jsonDataModules) {
  const raw = await readFile(path.join(root, src), "utf8");
  await writeFile(path.join(bundleDir, dest), `export default ${raw.trim()};\n`);
  modules[dest] = { type: "esm" };
}

await copyFile(
  path.join(buildDir, "lyren_worker.wasm"),
  path.join(bundleDir, "src/lyren_worker.wasm"),
);
modules["src/lyren_worker.wasm"] = { type: "wasm" };

const workerConfig = {
  name: WORKER_NAME,
  compatibilityDate: COMPATIBILITY_DATE,
  workersDev: false,
  previewUrls: false,
  domains: [CUSTOM_DOMAIN],
  manifest: {
    type: "complete",
    mainModule: "src/index.mjs",
    modules,
  },
};

const rootConfig = {
  producer: { name: "scripts/build-worker.mjs", version: "2.0.0" },
  buildContext: { isPreview: false },
};

await writeFile(
  path.join(workerDir, "worker.config.json"),
  `${JSON.stringify(workerConfig, null, 2)}\n`,
);
await writeFile(
  path.join(versionDir, "config.json"),
  `${JSON.stringify(rootConfig, null, 2)}\n`,
);

console.log(`build-worker: wrote ${path.relative(root, versionDir)} (Lyren + ESM)`);
