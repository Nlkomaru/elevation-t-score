// HTTP query parsing and routing logic migrated from src/lib.rs.
import type { AllDatasets, BaseRankedUniversity } from "./model.ts";

export type Language = "ja_JP" | "en_US";

export type RankingSelection =
  | { type: "top"; top: number | null }
  | { type: "university"; id: string };

export type RankingQueryResult =
  | { error: string }
  | { selection: RankingSelection; language: Language | null; error?: undefined };

export type ChartKey = keyof AllDatasets;

export interface ChartPayload {
  contentType: string;
  body: string;
}

export interface WorkerHandlerOptions {
  datasets: AllDatasets;
  rawDataJson: string;
  rawUniversitiesById: Map<string, string>;
  scalarHtml: string;
  openapiJson: string;
  renderChart: (
    key: ChartKey,
    rows: BaseRankedUniversity[],
    language: Language,
  ) => ChartPayload | Promise<ChartPayload>;
}

const INVALID_TOP = "top must be a single positive integer";
const INVALID_LANGUAGE = "language must be a single supported locale (ja_JP or en_US)";

export function parseTop(value: string): number | null {
  if (value.length === 0) return null;
  let count = 0;
  for (let i = 0; i < value.length; i++) {
    const code = value.charCodeAt(i);
    if (code < 48 || code > 57) return null;
    count = Math.min(Number.MAX_SAFE_INTEGER, count * 10 + (code - 48));
  }
  return count > 0 ? count : null;
}

export function parseRankingQuery(searchParams: URLSearchParams): RankingQueryResult {
  let top: number | null = null;
  let university: string | null = null;
  let language: Language | null = null;

  for (const [key, value] of searchParams.entries()) {
    if (key === "top") {
      if (top !== null) return { error: INVALID_TOP };
      const parsed = parseTop(value);
      if (parsed === null) return { error: INVALID_TOP };
      top = parsed;
    } else if (key === "university") {
      if (university !== null) return { error: "university must be supplied at most once" };
      university = value;
    } else if (key === "language") {
      if (language !== null) return { error: INVALID_LANGUAGE };
      if (value === "en_US") language = "en_US";
      else if (value === "ja_JP") language = "ja_JP";
      else return { error: INVALID_LANGUAGE };
    }
  }

  if (top !== null && university !== null) {
    return { error: "top and university cannot be combined" };
  }

  return {
    selection: university !== null ? { type: "university", id: university } : { type: "top", top },
    language,
  };
}

export function selectRows<T extends { university_id: string }>(
  selection: RankingSelection,
  allRows: T[],
): T[] | null {
  if (selection.type === "top") {
    const limit = selection.top === null ? allRows.length : Math.min(selection.top, allRows.length);
    return allRows.slice(0, limit);
  }
  const found = allRows.find((row) => row.university_id === selection.id);
  return found ? [found] : null;
}

export function localizeRows<T extends { name: { ja: string; en: string } }>(
  rows: T[],
  language: Language | null,
): Array<T & { display_name?: string }> {
  if (!language) return rows;
  const field = language === "en_US" ? "en" : "ja";
  return rows.map((row) => ({ ...row, display_name: row.name[field] }));
}

export function parseRawUniversityQuery(
  searchParams: URLSearchParams,
): { university: string | null; error?: undefined } | { error: string } {
  let university: string | null = null;
  for (const [key, value] of searchParams.entries()) {
    if (key === "university") {
      if (university !== null) return { error: "university must be specified once" };
      university = value;
    }
  }
  return { university };
}

export function jsonResponse(
  body: unknown,
  status = 200,
  extraHeaders: Record<string, string> = {},
): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "Content-Type": "application/json",
      ...extraHeaders,
    },
  });
}

export function errorResponse(status: number, message: string): Response {
  const headers: Record<string, string> = status === 405 ? { Allow: "GET" } : {};
  return jsonResponse({ error: message }, status, headers);
}

const KNOWN_PATHS = new Set<string>([
  "/",
  "/scalar",
  "/openapi.json",
  "/raw_data.json",
  "/stats",
  "/t-score",
  "/image/t-score",
  "/precipitation",
  "/image/precipitation",
  "/precipitation/stats",
  "/campus-count",
  "/image/campus-count",
  "/campus-count/stats",
  "/area",
  "/image/area",
  "/area/stats",
  "/coastline-distance",
  "/image/coastline-distance",
  "/coastline-distance/stats",
]);

export function createWorkerHandler({
  datasets,
  rawDataJson,
  rawUniversitiesById,
  scalarHtml,
  openapiJson,
  renderChart,
}: WorkerHandlerOptions): (request: Request) => Promise<Response> {
  const rankingRoutes = new Map<string, { key: ChartKey; image: boolean }>([
    ["/t-score", { key: "elevation", image: false }],
    ["/image/t-score", { key: "elevation", image: true }],
    ["/precipitation", { key: "precipitation", image: false }],
    ["/image/precipitation", { key: "precipitation", image: true }],
    ["/campus-count", { key: "campusCount", image: false }],
    ["/image/campus-count", { key: "campusCount", image: true }],
    ["/area", { key: "area", image: false }],
    ["/image/area", { key: "area", image: true }],
    ["/coastline-distance", { key: "coastlineDistance", image: false }],
    ["/image/coastline-distance", { key: "coastlineDistance", image: true }],
  ]);

  const statsRoutes = new Map<string, ChartKey>([
    ["/stats", "elevation"],
    ["/precipitation/stats", "precipitation"],
    ["/campus-count/stats", "campusCount"],
    ["/area/stats", "area"],
    ["/coastline-distance/stats", "coastlineDistance"],
  ]);

  return async function fetch(request: Request): Promise<Response> {
    const url = new URL(request.url);
    const { pathname, searchParams } = url;

    if (!KNOWN_PATHS.has(pathname)) {
      return errorResponse(404, "Not found");
    }
    if (request.method !== "GET") {
      return errorResponse(405, "Method not allowed");
    }

    if (pathname === "/") {
      return new Response(null, { status: 302, headers: { Location: "/scalar" } });
    }
    if (pathname === "/scalar") {
      return new Response(scalarHtml, {
        status: 200,
        headers: { "Content-Type": "text/html; charset=utf-8" },
      });
    }
    if (pathname === "/openapi.json") {
      return new Response(openapiJson, {
        status: 200,
        headers: { "Content-Type": "application/json" },
      });
    }
    if (pathname === "/raw_data.json") {
      const parsed = parseRawUniversityQuery(searchParams);
      if (parsed.error !== undefined) return errorResponse(400, parsed.error);
      if (parsed.university === null) {
        return new Response(rawDataJson, {
          status: 200,
          headers: { "Content-Type": "application/json" },
        });
      }
      const entry = rawUniversitiesById.get(parsed.university);
      if (!entry) return errorResponse(404, "University not found");
      return new Response(entry, {
        status: 200,
        headers: { "Content-Type": "application/json" },
      });
    }

    const statsKey = statsRoutes.get(pathname);
    if (statsKey) {
      return jsonResponse(datasets[statsKey].stats);
    }

    const rankingRoute = rankingRoutes.get(pathname);
    if (rankingRoute) {
      const query = parseRankingQuery(searchParams);
      if (query.error !== undefined) return errorResponse(400, query.error);
      const rows = selectRows(query.selection, datasets[rankingRoute.key].ranked);
      if (!rows) return errorResponse(404, "University not found");
      if (!rankingRoute.image) {
        return jsonResponse(localizeRows(rows, query.language));
      }
      const language: Language = query.language ?? "ja_JP";
      const contentLanguage = language === "en_US" ? "en-US" : "ja-JP";
      const image = await renderChart(rankingRoute.key, rows, language);
      return new Response(image.body, {
        status: 200,
        headers: {
          "Content-Type": image.contentType,
          "Content-Language": contentLanguage,
        },
      });
    }

    return errorResponse(404, "Not found");
  };
}
