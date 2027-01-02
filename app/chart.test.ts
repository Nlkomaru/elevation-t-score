import { describe, expect, it } from "vite-plus/test";
import { readFile } from "node:fs/promises";
import { instantiate } from "../build/lyren_worker.js";
import { renderChart } from "../src/chart.tsx";
import {
  type AllDatasets,
  type SourceDataset,
  type SourcePrecipitationDataset,
  buildElevationDataset,
  buildPrecipitationDataset,
} from "../src/model.ts";
import { createWorkerHandler } from "../src/router.ts";

const loadJson = async <T>(rel: string): Promise<T> =>
  JSON.parse(await readFile(new URL(rel, import.meta.url), "utf8")) as T;

describe("Hono JSX chart and worker handler", () => {
  it("renderChart generates valid Japanese and English SVG charts", async () => {
    const wasm = await readFile(new URL("../build/lyren_worker.wasm", import.meta.url));
    const math = await instantiate({ wasm });
    const base = await loadJson<SourceDataset>("../national-universities.json");
    const precip = await loadJson<SourcePrecipitationDataset>("../precipitation-2026.json");

    const elevation = buildElevationDataset(base, math);
    const ja = renderChart("elevation", elevation.ranked.slice(0, 5), "ja_JP");
    expect(ja.contentType).toBe("image/svg+xml; charset=utf-8");
    expect(ja.body.startsWith("<svg")).toBe(true);
    expect(ja.body).toContain("大学の標高ランキング");

    const precipitation = buildPrecipitationDataset(base, precip, math);
    const en = renderChart("precipitation", precipitation.ranked.slice(0, 3), "en_US");
    expect(en.body).toContain("University 2026 precipitation rankings");
  });

  it("createWorkerHandler serves stats, rankings, charts, and errors", async () => {
    const wasm = await readFile(new URL("../build/lyren_worker.wasm", import.meta.url));
    const math = await instantiate({ wasm });
    const base = await loadJson<SourceDataset>("../national-universities.json");
    const elevation = buildElevationDataset(base, math);

    const fetch = createWorkerHandler({
      datasets: { elevation } as AllDatasets,
      rawDataJson: JSON.stringify(base),
      rawUniversitiesById: new Map(base.universities.map((u) => [u.id, JSON.stringify(u)])),
      scalarHtml: "<h1>Scalar</h1>",
      openapiJson: '{"openapi":"3.1.0"}',
      renderChart,
    });

    const statsRes = await fetch(new Request("https://example.com/stats"));
    expect(statsRes.status).toBe(200);
    const stats = (await statsRes.json()) as { university_count: number };
    expect(stats.university_count).toBe(85);

    const rankRes = await fetch(new Request("https://example.com/t-score?top=2&language=ja_JP"));
    expect(rankRes.status).toBe(200);
    const rows = (await rankRes.json()) as Array<{ display_name?: string }>;
    expect(rows).toHaveLength(2);
    expect("display_name" in rows[0]).toBe(true);

    const chartRes = await fetch(new Request("https://example.com/image/t-score?top=3&language=en_US"));
    expect(chartRes.status).toBe(200);
    expect(chartRes.headers.get("Content-Type")).toBe("image/svg+xml; charset=utf-8");
    expect(chartRes.headers.get("Content-Language")).toBe("en-US");

    const methodRes = await fetch(new Request("https://example.com/stats", { method: "POST" }));
    expect(methodRes.status).toBe(405);
    expect(methodRes.headers.get("Allow")).toBe("GET");

    const notFoundRes = await fetch(new Request("https://example.com/does-not-exist"));
    expect(notFoundRes.status).toBe(404);
  });
});
