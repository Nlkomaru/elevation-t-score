import { describe, expect, it } from "vite-plus/test";
import { mathHelpers } from "../src/math.ts";

describe("math helpers", () => {
  it("handles normal and zero stddev in z_score and t_score", () => {
    expect(mathHelpers.z_score([60, 50, 10])).toBe(1);
    expect(mathHelpers.z_score([50, 50, 0])).toBe(0);
    expect(mathHelpers.t_score([60, 50, 10])).toBe(60);
    expect(mathHelpers.t_score([50, 50, 0])).toBe(50);
  });

  it("computes clamp and lerp", () => {
    expect(mathHelpers.clamp([15, 0, 10])).toBe(10);
    expect(mathHelpers.clamp([-5, 0, 10])).toBe(0);
    expect(mathHelpers.clamp([4, 0, 10])).toBe(4);
    expect(mathHelpers.lerp([0, 100, 0.25])).toBe(25);
  });

  it("matches population stats helpers", () => {
    const values = [10, 20, 30, 40, 50];
    const sum = values.reduce((a, b) => a + b, 0);
    const mean = mathHelpers.mean_add([sum, values.length]);
    expect(mean).toBe(30);
    expect(mathHelpers.mean_add([10, 0])).toBe(0);
    expect(mathHelpers.sq_diff([50, 30])).toBe(400);
    const sqSum = values.reduce((acc, v) => mathHelpers.variance_add([acc, v, mean]), 0);
    expect(mathHelpers.mean_add([sqSum, values.length])).toBe(200);
  });
});
