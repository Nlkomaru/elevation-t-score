// Cloudflare Worker entrypoint powered by Lyren Wasm + ES Modules.
import wasmModule from "./lyren_worker.wasm";
import { instantiate } from "./lyren_worker.js";
import rawData from "../national-universities.json" with { type: "json" };
import precipitationData from "../precipitation-2026.json" with { type: "json" };
import areaData from "../land-area-2026.json" with { type: "json" };
import coastlineData from "../coastline-distance.json" with { type: "json" };
import satelliteData from "../satellite-campuses.json" with { type: "json" };
import openapiJson from "./openapi.json" with { type: "json" };
import {
  buildAreaDataset,
  buildCampusCountDataset,
  buildCoastlineDistanceDataset,
  buildElevationDataset,
  buildPrecipitationDataset,
} from "./model.mjs";
import { createWorkerHandler } from "./router.mjs";
import { renderChart } from "./chart.mjs";

const SCALAR_HTML = `<!doctype html>
<html>
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>National Universities API</title>
  </head>
  <body>
    <script id="api-reference" data-url="/openapi.json"></script>
    <script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference"></script>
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
    const handler = await getHandler();
    return handler(request);
  },
};
