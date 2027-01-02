import { readFile } from "node:fs/promises";
import { describe, expect, it } from "vite-plus/test";
import { instantiate } from "../build/lyren_worker.js";

async function loadModule() {
  const wasm = await readFile(new URL("../build/lyren_worker.wasm", import.meta.url));
  return instantiate({ wasm });
}

describe("lyren wasm math helpers", () => {
  it("handles normal and zero stddev in z_score and t_score", async () => {
    const mod = await loadModule();
    expect(mod.z_score([60, 50, 10])).toBe(1);
    expect(mod.z_score([50, 50, 0])).toBe(0);
    expect(mod.t_score([60, 50, 10])).toBe(60);
    expect(mod.t_score([50, 50, 0])).toBe(50);
  });

  it("computes clamp and lerp", async () => {
    const mod = await loadModule();
    expect(mod.clamp([15, 0, 10])).toBe(10);
    expect(mod.clamp([-5, 0, 10])).toBe(0);
    expect(mod.clamp([4, 0, 10])).toBe(4);
    expect(mod.lerp([0, 100, 0.25])).toBe(25);
  });

  it("matches population stats helpers", async () => {
    const mod = await loadModule();
    const values = [10, 20, 30, 40, 50];
    const sum = values.reduce((a, b) => a + b, 0);
    const mean = mod.mean_add([sum, values.length]);
    expect(mean).toBe(30);
    expect(mod.mean_add([10, 0])).toBe(0);
    expect(mod.sq_diff([50, 30])).toBe(400);
    const sqSum = values.reduce((acc, v) => mod.variance_add([acc, v, mean]), 0);
    expect(mod.mean_add([sqSum, values.length])).toBe(200);
  });
});
