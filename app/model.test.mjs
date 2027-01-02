import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { instantiate } from "../build/lyren_worker.js";
import {
  buildAreaDataset,
  buildCampusCountDataset,
  buildCoastlineDistanceDataset,
  buildElevationDataset,
  buildPrecipitationDataset,
} from "../src/model.mjs";

const loadJson = async (rel) =>
  JSON.parse(await readFile(new URL(rel, import.meta.url), "utf8"));

async function loadMath() {
  const wasm = await readFile(new URL("../build/lyren_worker.wasm", import.meta.url));
  return instantiate({ wasm });
}

test("all five bundled datasets match Rust baseline stats", async () => {
  const [math, base, precip, satellites, area, distance] = await Promise.all([
    loadMath(),
    loadJson("../national-universities.json"),
    loadJson("../precipitation-2026.json"),
    loadJson("../satellite-campuses.json"),
    loadJson("../land-area-2026.json"),
    loadJson("../coastline-distance.json"),
  ]);

  const elevation = buildElevationDataset(base, math);
  assert.equal(elevation.ranked.length, 85);
  assert.equal(elevation.stats.university_count, 85);
  assert.equal(elevation.stats.headquarters_count, 85);

  const precipitation = buildPrecipitationDataset(base, precip, math);
  assert.equal(precipitation.ranked.length, 85);
  assert.equal(precipitation.stats.year, 2026);
  assert.equal(precipitation.ranked[0].university_id, "university-of-miyazaki");

  const campusCount = buildCampusCountDataset(base, satellites, math);
  assert.equal(campusCount.ranked.length, 85);
  assert.equal(campusCount.stats.base_campus_count, 205);
  assert.equal(campusCount.stats.satellite_campus_count, 123);
  assert.equal(campusCount.stats.campus_count, 328);
  assert.equal(campusCount.ranked[0].university_id, "kochi-university");

  const landArea = buildAreaDataset(base, area, math);
  assert.equal(landArea.ranked.length, 85);
  assert.equal(landArea.stats.year, 2026);
  assert.equal(landArea.ranked[0].university_id, "hokkaido-university");

  const coastline = buildCoastlineDistanceDataset(base, distance, math);
  assert.equal(coastline.ranked.length, 85);
  assert.equal(coastline.ranked[0].university_id, "gunma-university");
  assert.equal(coastline.ranked[84].university_id, "mie-university");
});
