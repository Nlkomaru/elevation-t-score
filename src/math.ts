// Pure TypeScript math helpers replacing the tiny Lyren Wasm module.

export interface MathHelpers {
  readonly z_score: (args: [number, number, number]) => number;
  readonly t_score: (args: [number, number, number]) => number;
  readonly clamp: (args: [number, number, number]) => number;
  readonly lerp: (args: [number, number, number]) => number;
  readonly sq_diff: (args: [number, number]) => number;
  readonly mean_add: (args: [number, number]) => number;
  readonly variance_add: (args: [number, number, number]) => number;
}

export const mathHelpers: MathHelpers = {
  z_score: ([value, mean, stdDev]) => (stdDev === 0 ? 0 : (value - mean) / stdDev),
  t_score: ([value, mean, stdDev]) => 50 + 10 * (stdDev === 0 ? 0 : (value - mean) / stdDev),
  clamp: ([value, minVal, maxVal]) =>
    value < minVal ? minVal : value > maxVal ? maxVal : value,
  lerp: ([a, b, t]) => a + (b - a) * t,
  sq_diff: ([value, mean]) => {
    const d = value - mean;
    return d * d;
  },
  mean_add: ([sum, count]) => (count === 0 ? 0 : sum / count),
  variance_add: ([acc, value, mean]) => {
    const d = value - mean;
    return acc + d * d;
  },
};
