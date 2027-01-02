#!/usr/bin/env node
// Build the Lyren Wasm module, bundle the Hono + Hono JSX Worker with vp, and
// package `.cloudflare/output/v1` for `cf deploy --prebuilt`.
import { spawnSync } from "node:child_process";
import { copyFile, mkdir, rm, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const buildDir = path.join(root, "build");
const distDir = path.join(root, "dist");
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

// 2. Copy generated Lyren JS bindings next to src/index.tsx for bundling.
await copyFile(path.join(buildDir, "lyren_worker.js"), path.join(root, "src", "lyren_worker.js"));

// 3. Bundle Hono + Hono JSX + JSON datasets with vp (Rolldown).
const vpBuild = spawnSync("pnpm", ["exec", "vp", "build"], {
  cwd: root,
  stdio: "inherit",
});
if (vpBuild.status !== 0) process.exit(vpBuild.status ?? 1);

// 4. Package Cloudflare Build Output.
await mkdir(bundleDir, { recursive: true });
await copyFile(path.join(distDir, "index.js"), path.join(bundleDir, "index.js"));
await copyFile(
  path.join(buildDir, "lyren_worker.wasm"),
  path.join(bundleDir, "lyren_worker.wasm"),
);

const workerConfig = {
  name: WORKER_NAME,
  compatibilityDate: COMPATIBILITY_DATE,
  workersDev: false,
  previewUrls: false,
  domains: [CUSTOM_DOMAIN],
  manifest: {
    type: "complete",
    mainModule: "index.js",
    modules: {
      "index.js": { type: "esm" },
      "lyren_worker.wasm": { type: "wasm" },
    },
  },
};

const rootConfig = {
  producer: { name: "scripts/build-worker.mjs", version: "4.0.0" },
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

console.log(`build-worker: wrote ${path.relative(root, versionDir)} (Lyren + Hono + vp)`);
