// Cloudflare Worker entrypoint powered by Hono + Hono JSX + Lyren Wasm.
import { Hono } from "hono";
import wasmModule from "./lyren_worker.wasm";
import { instantiate } from "./lyren_worker.js";
import rawData from "../national-universities.json";
import precipitationData from "../precipitation-2026.json";
import areaData from "../land-area-2026.json";
import coastlineData from "../coastline-distance.json";
import satelliteData from "../satellite-campuses.json";
import openapiJson from "./openapi.json";
import {
  type AllDatasets,
  type LyrenMath,
  buildAreaDataset,
  buildCampusCountDataset,
  buildCoastlineDistanceDataset,
  buildElevationDataset,
  buildPrecipitationDataset,
} from "./model.ts";
import {
  type ChartKey,
  type Language,
  localizeRows,
  parseRankingQuery,
  parseRawUniversityQuery,
  selectRows,
} from "./router.ts";
import { renderChart } from "./chart.tsx";
import { ScalarPage } from "./scalar.tsx";

const rawDataJson = JSON.stringify(rawData);
const rawUniversitiesById = new Map<string, string>(
  rawData.universities.map((u) => [u.id, JSON.stringify(u)]),
);
const openapiText = JSON.stringify(openapiJson);

let appPromise: Promise<Hono> | null = null;

function buildApp(datasets: AllDatasets): Hono {
  const app = new Hono();

  app.onError((error, c) => {
    console.error("Worker request failed:", error);
    return c.json({ error: "Internal server error" }, 500);
  });

  app.notFound((c) => c.json({ error: "Not found" }, 404));

  const getOnly = (c: { header: (k: string, v: string) => void; json: (b: unknown, s: 405) => Response }) => {
    c.header("Allow", "GET");
    return c.json({ error: "Method not allowed" }, 405);
  };

  app.get("/", (c) => c.redirect("/scalar", 302));
  app.all("/", getOnly);

  app.get("/scalar", (c) => c.html(<ScalarPage />));
  app.all("/scalar", getOnly);

  app.get("/openapi.json", (c) =>
    c.body(openapiText, 200, { "Content-Type": "application/json" }),
  );
  app.all("/openapi.json", getOnly);

  app.get("/raw_data.json", (c) => {
    const parsed = parseRawUniversityQuery(new URL(c.req.url).searchParams);
    if (parsed.error !== undefined) {
      return c.json({ error: parsed.error }, 400);
    }
    if (parsed.university === null) {
      return c.body(rawDataJson, 200, { "Content-Type": "application/json" });
    }
    const entry = rawUniversitiesById.get(parsed.university);
    if (!entry) {
      return c.json({ error: "University not found" }, 404);
    }
    return c.body(entry, 200, { "Content-Type": "application/json" });
  });
  app.all("/raw_data.json", getOnly);

  const registerStats = (path: string, key: ChartKey) => {
    app.get(path, (c) => c.json(datasets[key].stats));
    app.all(path, getOnly);
  };

  const registerRanking = (path: string, imagePath: string, key: ChartKey) => {
    app.get(path, (c) => {
      const query = parseRankingQuery(new URL(c.req.url).searchParams);
      if (query.error !== undefined) return c.json({ error: query.error }, 400);
      const rows = selectRows(query.selection, datasets[key].ranked);
      if (!rows) return c.json({ error: "University not found" }, 404);
      return c.json(localizeRows(rows, query.language));
    });
    app.all(path, getOnly);

    app.get(imagePath, (c) => {
      const query = parseRankingQuery(new URL(c.req.url).searchParams);
      if (query.error !== undefined) return c.json({ error: query.error }, 400);
      const rows = selectRows(query.selection, datasets[key].ranked);
      if (!rows) return c.json({ error: "University not found" }, 404);
      const language: Language = query.language ?? "ja_JP";
      const contentLanguage = language === "en_US" ? "en-US" : "ja-JP";
      const image = renderChart(key, rows, language);
      return c.body(image.body, 200, {
        "Content-Type": image.contentType,
        "Content-Language": contentLanguage,
      });
    });
    app.all(imagePath, getOnly);
  };

  registerStats("/stats", "elevation");
  registerStats("/precipitation/stats", "precipitation");
  registerStats("/campus-count/stats", "campusCount");
  registerStats("/area/stats", "area");
  registerStats("/coastline-distance/stats", "coastlineDistance");

  registerRanking("/t-score", "/image/t-score", "elevation");
  registerRanking("/precipitation", "/image/precipitation", "precipitation");
  registerRanking("/campus-count", "/image/campus-count", "campusCount");
  registerRanking("/area", "/image/area", "area");
  registerRanking("/coastline-distance", "/image/coastline-distance", "coastlineDistance");

  return app;
}

async function getApp(): Promise<Hono> {
  if (!appPromise) {
    appPromise = instantiate({ wasm: wasmModule }).then((math: LyrenMath) => {
      const datasets: AllDatasets = {
        elevation: buildElevationDataset(rawData, math),
        precipitation: buildPrecipitationDataset(rawData, precipitationData, math),
        campusCount: buildCampusCountDataset(rawData, satelliteData, math),
        area: buildAreaDataset(rawData, areaData, math),
        coastlineDistance: buildCoastlineDistanceDataset(rawData, coastlineData, math),
      };
      return buildApp(datasets);
    });
  }
  return appPromise;
}

export default {
  async fetch(request: Request): Promise<Response> {
    const app = await getApp();
    return app.fetch(request);
  },
};
