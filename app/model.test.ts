import { readFile } from "node:fs/promises";
import { describe, expect, it } from "vite-plus/test";
import { mathHelpers } from "../src/math.ts";
import {
  type SourceAreaDataset,
  type SourceCoastlineDistanceDataset,
  type SourceDataset,
  type SourcePrecipitationDataset,
  type SourceSatelliteDataset,
  buildAreaDataset,
  buildCampusCountDataset,
  buildCoastlineDistanceDataset,
  buildElevationDataset,
  buildPrecipitationDataset,
} from "../src/model.ts";

const loadJson = async <T>(rel: string): Promise<T> =>
  JSON.parse(await readFile(new URL(rel, import.meta.url), "utf8")) as T;

describe("model datasets", () => {
  it("matches baseline stats for all five bundled datasets", async () => {
    const [base, precip, satellites, area, distance] = await Promise.all([
      loadJson<SourceDataset>("../national-universities.json"),
      loadJson<SourcePrecipitationDataset>("../precipitation-2026.json"),
      loadJson<SourceSatelliteDataset>("../satellite-campuses.json"),
      loadJson<SourceAreaDataset>("../land-area-2026.json"),
      loadJson<SourceCoastlineDistanceDataset>("../coastline-distance.json"),
    ]);

    const elevation = buildElevationDataset(base, mathHelpers);
    expect(elevation.ranked).toHaveLength(85);
    expect(elevation.stats.university_count).toBe(85);
    expect(elevation.stats.headquarters_count).toBe(85);

    const precipitation = buildPrecipitationDataset(base, precip, mathHelpers);
    expect(precipitation.ranked).toHaveLength(85);
    expect(precipitation.stats.year).toBe(2026);
    expect(precipitation.ranked[0].university_id).toBe("university-of-miyazaki");

    const campusCount = buildCampusCountDataset(base, satellites, mathHelpers);
    expect(campusCount.ranked).toHaveLength(85);
    expect(campusCount.stats.base_campus_count).toBe(205);
    expect(campusCount.stats.satellite_campus_count).toBe(123);
    expect(campusCount.stats.campus_count).toBe(328);
    expect(campusCount.ranked[0].university_id).toBe("kochi-university");

    const landArea = buildAreaDataset(base, area, mathHelpers);
    expect(landArea.ranked).toHaveLength(85);
    expect(landArea.stats.year).toBe(2026);
    expect(landArea.ranked[0].university_id).toBe("hokkaido-university");

    const coastline = buildCoastlineDistanceDataset(base, distance, mathHelpers);
    expect(coastline.ranked).toHaveLength(85);
    expect(coastline.ranked[0].university_id).toBe("gunma-university");
    expect(coastline.ranked[84].university_id).toBe("mie-university");
  });
});
