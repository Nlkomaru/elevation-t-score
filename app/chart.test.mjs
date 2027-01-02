import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { instantiate } from "../build/lyren_worker.js";
import { renderChart } from "../src/chart.mjs";
import {
  buildElevationDataset,
  buildPrecipitationDataset,
} from "../src/model.mjs";
import { createWorkerHandler } from "../src/router.mjs";

const loadJson = async (rel) =>
  JSON.parse(await readFile(new URL(rel, import.meta.url), "utf8"));

test("renderChart generates valid Japanese and English SVG charts", async () => {
  const wasm = await readFile(new URL("../build/lyren_worker.wasm", import.meta.url));
  const math = await instantiate({ wasm });
  const base = await loadJson("../national-universities.json");
  const precip = await loadJson("../precipitation-2026.json");

  const elevation = buildElevationDataset(base, math);
  const ja = renderChart("elevation", elevation.ranked.slice(0, 5), "ja_JP");
  assert.equal(ja.contentType, "image/svg+xml; charset=utf-8");
  assert.ok(ja.body.startsWith("<svg"));
  assert.ok(ja.body.includes("大学の標高ランキング"));

  const precipitation = buildPrecipitationDataset(base, precip, math);
  const en = renderChart("precipitation", precipitation.ranked.slice(0, 3), "en_US");
  assert.ok(en.body.includes("University 2026 precipitation rankings"));
});

test("createWorkerHandler serves stats, rankings, charts, and errors", async () => {
  const wasm = await readFile(new URL("../build/lyren_worker.wasm", import.meta.url));
  const math = await instantiate({ wasm });
  const base = await loadJson("../national-universities.json");
  const elevation = buildElevationDataset(base, math);

  const fetch = createWorkerHandler({
    datasets: { elevation },
    rawDataJson: JSON.stringify(base),
    rawUniversitiesById: new Map(base.universities.map((u) => [u.id, JSON.stringify(u)])),
    scalarHtml: "<h1>Scalar</h1>",
    openapiJson: '{"openapi":"3.1.0"}',
    renderChart,
  });

  const statsRes = await fetch(new Request("https://example.com/stats"));
  assert.equal(statsRes.status, 200);
  const stats = await statsRes.json();
  assert.equal(stats.university_count, 85);

  const rankRes = await fetch(new Request("https://example.com/t-score?top=2&language=ja_JP"));
  assert.equal(rankRes.status, 200);
  const rows = await rankRes.json();
  assert.equal(rows.length, 2);
  assert.ok("display_name" in rows[0]);

  const chartRes = await fetch(new Request("https://example.com/image/t-score?top=3&language=en_US"));
  assert.equal(chartRes.status, 200);
  assert.equal(chartRes.headers.get("Content-Type"), "image/svg+xml; charset=utf-8");
  assert.equal(chartRes.headers.get("Content-Language"), "en-US");

  const methodRes = await fetch(new Request("https://example.com/stats", { method: "POST" }));
  assert.equal(methodRes.status, 405);
  assert.equal(methodRes.headers.get("Allow"), "GET");

  const notFoundRes = await fetch(new Request("https://example.com/does-not-exist"));
  assert.equal(notFoundRes.status, 404);
});
