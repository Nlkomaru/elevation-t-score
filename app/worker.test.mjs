import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { instantiate } from "../build/lyren_worker.js";

async function loadModule() {
  const wasm = await readFile(new URL("../build/lyren_worker.wasm", import.meta.url));
  return instantiate({ wasm });
}

test("z_score and t_score handle normal and zero stddev", async () => {
  const mod = await loadModule();
  assert.equal(mod.z_score([60, 50, 10]), 1);
  assert.equal(mod.z_score([50, 50, 0]), 0);
  assert.equal(mod.t_score([60, 50, 10]), 60);
  assert.equal(mod.t_score([50, 50, 0]), 50);
});

test("clamp and lerp compute expected values", async () => {
  const mod = await loadModule();
  assert.equal(mod.clamp([15, 0, 10]), 10);
  assert.equal(mod.clamp([-5, 0, 10]), 0);
  assert.equal(mod.clamp([4, 0, 10]), 4);
  assert.equal(mod.lerp([0, 100, 0.25]), 25);
});

test("mean_add, sq_diff, and variance_add match population stats", async () => {
  const mod = await loadModule();
  const values = [10, 20, 30, 40, 50];
  const sum = values.reduce((a, b) => a + b, 0);
  const mean = mod.mean_add([sum, values.length]);
  assert.equal(mean, 30);
  assert.equal(mod.mean_add([10, 0]), 0);
  assert.equal(mod.sq_diff([50, 30]), 400);
  const sqSum = values.reduce((acc, v) => mod.variance_add([acc, v, mean]), 0);
  const variance = mod.mean_add([sqSum, values.length]);
  assert.equal(variance, 200);
});
