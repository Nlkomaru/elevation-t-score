#!/usr/bin/env node
// Build the Worker with worker-build and package it as a Cloudflare Build
// Output tree (`.cloudflare/output/v1`) for `cf deploy --prebuilt`.
import { spawnSync } from "node:child_process";
import { copyFile, mkdir, rm, writeFile } from "node:fs/promises";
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

// Modules emitted by worker-build 0.9.0. `index.js` is the bundled Worker
// entrypoint and imports the sibling Wasm module with `import source`.
const MODULES = {
  "index.js": "esm",
  "index_bg.wasm": "wasm",
};

function fail(message) {
  console.error(`build-worker: ${message}`);
  process.exit(1);
}

await rm(outputRoot, { recursive: true, force: true });

const build = spawnSync("worker-build", ["--release", "--locked"], {
  cwd: root,
  stdio: "inherit",
  env: {
    ...process.env,
    RUSTUP_TOOLCHAIN: process.env.RUSTUP_TOOLCHAIN ?? "stable",
  },
});

if (build.error?.code === "ENOENT") {
  fail(
    'worker-build was not found. Install it with `cargo install worker-build --version "=0.9.0" --locked`.',
  );
}
if (build.error) fail(build.error.message);
if (build.signal) fail(`worker-build was terminated by ${build.signal}`);
if (build.status !== 0) process.exit(build.status ?? 1);

await mkdir(bundleDir, { recursive: true });

for (const filename of Object.keys(MODULES)) {
  await copyFile(path.join(buildDir, filename), path.join(bundleDir, filename));
}

const manifest = {
  type: "complete",
  mainModule: "index.js",
  modules: Object.fromEntries(
    Object.entries(MODULES).map(([filename, type]) => [filename, { type }]),
  ),
};

const workerConfig = {
  name: WORKER_NAME,
  compatibilityDate: COMPATIBILITY_DATE,
  workersDev: false,
  previewUrls: false,
  domains: [CUSTOM_DOMAIN],
  manifest,
};

const rootConfig = {
  producer: { name: "scripts/build-worker.mjs", version: "1.0.0" },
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

console.log(`build-worker: wrote ${path.relative(root, versionDir)}`);
