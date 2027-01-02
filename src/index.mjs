// Cloudflare Worker entrypoint powered by Lyren Wasm + ES Modules.
import wasmModule from "./lyren_worker.wasm";
import { instantiate } from "./lyren_worker.js";
import rawData from "./data/national-universities.mjs";
import precipitationData from "./data/precipitation-2026.mjs";
import areaData from "./data/land-area-2026.mjs";
import coastlineData from "./data/coastline-distance.mjs";
import satelliteData from "./data/satellite-campuses.mjs";
import openapiJson from "./data/openapi.mjs";
import {
  buildAreaDataset,
  buildCampusCountDataset,
  buildCoastlineDistanceDataset,
  buildElevationDataset,
  buildPrecipitationDataset,
} from "./model.mjs";
import { createWorkerHandler, errorResponse } from "./router.mjs";
import { renderChart } from "./chart.mjs";

const SCALAR_HTML = `<!doctype html>
<html lang="ja">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>国立大学 標高偏差値 API</title>
  </head>
  <body>
    <noscript>
      <p>API specification: <a href="/openapi.json">/openapi.json</a></p>
    </noscript>
    <script id="api-reference" data-url="/openapi.json"></script>
    <script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference@1.86.1"></script>
  </body>
</html>
`;

const rawDataJson = JSON.stringify(rawData);
const rawUniversitiesById = new Map(
  rawData.universities.map((u) => [u.id, JSON.stringify(u)]),
);
const openapiText = JSON.stringify(openapiJson);

let handlerPromise = null;

async function getHandler() {
  if (!handlerPromise) {
    handlerPromise = instantiate({ wasm: wasmModule }).then((math) => {
      const datasets = {
        elevation: buildElevationDataset(rawData, math),
        precipitation: buildPrecipitationDataset(rawData, precipitationData, math),
        campusCount: buildCampusCountDataset(rawData, satelliteData, math),
        area: buildAreaDataset(rawData, areaData, math),
        coastlineDistance: buildCoastlineDistanceDataset(rawData, coastlineData, math),
      };
      return createWorkerHandler({
        datasets,
        rawDataJson,
        rawUniversitiesById,
        scalarHtml: SCALAR_HTML,
        openapiJson: openapiText,
        renderChart,
      });
    });
  }
  return handlerPromise;
}

export default {
  async fetch(request) {
    try {
      const handler = await getHandler();
      return await handler(request);
    } catch (error) {
      console.error("Worker request failed:", error);
      return errorResponse(500, "Internal server error");
    }
  },
};
