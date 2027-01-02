// Hono JSX SVG bar chart renderer.
import type {
  AreaRankedUniversity,
  BaseRankedUniversity,
  CampusCountRankedUniversity,
  CoastlineDistanceRankedUniversity,
  ElevationRankedUniversity,
  PrecipitationRankedUniversity,
} from "./model.ts";
import type { ChartKey, ChartPayload, Language } from "./router.ts";

interface ChartLabels {
  titleJa: string;
  subtitleJa: string;
  valueJa: string;
  titleEn: string;
  subtitleEn: string;
  valueEn: string;
  format: (row: BaseRankedUniversity) => string;
}

const INK = "#162337";
const MUTED = "#435266";
const WHITE = "#ffffff";
const STRIPE = "#eff4fa";
const RULE = "#c1cddc";
const POSITIVE = "#006c74";
const NEGATIVE = "#9f3c23";

const PAD = 16;
const PLOT_WIDTH = 320;
const ROW_TOP = 94;
const ROW_HEIGHT = 20;
const SCORE_WIDTH = 72;
const VALUE_WIDTH = 88;
const NAME_X = PAD + 52;

const LABELS: Record<ChartKey, ChartLabels> = {
  elevation: {
    titleJa: "大学の標高ランキング",
    subtitleJa: "標高の偏差値（平均50、標準偏差10）",
    valueJa: "標高 (m)",
    titleEn: "University elevation rankings",
    subtitleEn: "Elevation T-score (unitless) | Mean 50, SD 10",
    valueEn: "ELEV (M)",
    format: (row) => `${(row as ElevationRankedUniversity).elevation_m.toFixed(1)}`,
  },
  precipitation: {
    titleJa: "大学の2026年年間降水量ランキング",
    subtitleJa: "2026年年間降水量の偏差値（平均50、標準偏差10）",
    valueJa: "降水量 (mm)",
    titleEn: "University 2026 precipitation rankings",
    subtitleEn: "2026 annual precipitation T-score | Mean 50, SD 10",
    valueEn: "RAIN (MM)",
    format: (row) => `${(row as PrecipitationRankedUniversity).precipitation_mm.toFixed(1)}`,
  },
  campusCount: {
    titleJa: "大学のキャンパス数ランキング",
    subtitleJa: "キャンパス数の偏差値（平均50、標準偏差10）",
    valueJa: "キャンパス数",
    titleEn: "University campus count rankings",
    subtitleEn: "Campus count T-score | Mean 50, SD 10",
    valueEn: "CAMPUSES",
    format: (row) => `${(row as CampusCountRankedUniversity).campus_count}`,
  },
  area: {
    titleJa: "大学の総面積ランキング",
    subtitleJa: "保有土地総面積の偏差値（平均50、標準偏差10）",
    valueJa: "面積 (km2)",
    titleEn: "University total land area rankings",
    subtitleEn: "Total land area T-score | Mean 50, SD 10",
    valueEn: "AREA(KM2)",
    format: (row) => `${((row as AreaRankedUniversity).area_m2 / 1_000_000).toFixed(2)}`,
  },
  coastlineDistance: {
    titleJa: "大学の海岸線距離ランキング",
    subtitleJa: "海岸線からの距離の偏差値（平均50、標準偏差10）",
    valueJa: "距離 (km)",
    titleEn: "University coastline distance rankings",
    subtitleEn: "Coastline distance T-score | Mean 50, SD 10",
    valueEn: "DIST (KM)",
    format: (row) => `${(row as CoastlineDistanceRankedUniversity).coastline_distance_km.toFixed(2)}`,
  },
};

function estimateTextWidth(text: string, isJa: boolean): number {
  let width = 0;
  for (const ch of text) {
    width += ch.charCodeAt(0) > 0x7f ? (isJa ? 14 : 10) : 8;
  }
  return width;
}

function createScale(scores: number[]): {
  low: number;
  high: number;
  offset: (score: number) => number;
} {
  let min = 0;
  let max = 0;
  for (const score of scores) {
    if (score < min) min = score;
    if (score > max) max = score;
  }
  const low = Math.min(min, 0);
  const high = Math.max(max, 0);
  const span = high - low || 1;
  return {
    low,
    high,
    offset: (score) => ((score - low) / span) * PLOT_WIDTH,
  };
}

export function ChartSvg({
  chartKey,
  rows,
  language = "ja_JP",
}: {
  chartKey: ChartKey;
  rows: BaseRankedUniversity[];
  language?: Language;
}) {
  const meta = LABELS[chartKey];
  const isJa = language === "ja_JP";
  const title = isJa ? meta.titleJa : meta.titleEn;
  const subtitle = isJa ? meta.subtitleJa : meta.subtitleEn;
  const rankHeader = isJa ? "順位" : "RANK";
  const nameHeader = isJa ? "大学" : "UNIVERSITY";
  const scaleHeader = isJa ? "偏差値の目盛り" : "T-SCORE SCALE";
  const scoreHeader = isJa ? "偏差値" : "T-SCORE";
  const valueHeader = isJa ? meta.valueJa : meta.valueEn;
  const emptyText = isJa ? "該当する大学なし" : "No matching university";

  const maxNameWidth = rows.reduce((max, row) => {
    const label = isJa ? row.name.ja : row.name.en;
    return Math.max(max, estimateTextWidth(label, isJa));
  }, estimateTextWidth(isJa ? nameHeader : emptyText, isJa));

  const nameWidth = Math.max(140, Math.min(420, maxNameWidth + 12));
  const plotX = NAME_X + nameWidth + PAD;
  const scoreX = plotX + PLOT_WIDTH + PAD;
  const valueX = scoreX + SCORE_WIDTH + PAD;
  const width = valueX + VALUE_WIDTH + PAD;
  const lastY = ROW_TOP + Math.max(rows.length, 1) * ROW_HEIGHT;
  const height = lastY + 28;

  const scale = createScale(rows.map((r) => r.t_score));
  const zeroX = plotX + scale.offset(0);

  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width={width}
      height={height}
      viewBox={`0 0 ${width} ${height}`}
    >
      <rect width={width} height={height} fill={WHITE} />
      <g font-family="system-ui, -apple-system, 'Noto Sans JP', sans-serif">
        <text x={PAD} y="30" font-size="18" font-weight="700" fill={INK}>
          {title}
        </text>
        <text x={PAD} y="52" font-size="12" fill={MUTED}>
          {subtitle}
        </text>
        <line x1={PAD} y1="64" x2={width - PAD} y2="64" stroke={RULE} />
        <text x={PAD} y="82" font-size="11" font-weight="600" fill={MUTED}>
          {rankHeader}
        </text>
        <text x={NAME_X} y="82" font-size="11" font-weight="600" fill={MUTED}>
          {nameHeader}
        </text>
        <text x={plotX} y="82" font-size="11" font-weight="600" fill={MUTED}>
          {scaleHeader}
        </text>
        <text x={scoreX + SCORE_WIDTH} y="82" text-anchor="end" font-size="11" font-weight="600" fill={MUTED}>
          {scoreHeader}
        </text>
        <text x={valueX + VALUE_WIDTH} y="82" text-anchor="end" font-size="11" font-weight="600" fill={MUTED}>
          {valueHeader}
        </text>
        <line x1={PAD} y1="88" x2={width - PAD} y2="88" stroke={RULE} />

        {rows.length === 0 ? (
          <text x={NAME_X} y={ROW_TOP + 14} font-size="12" fill={MUTED}>
            {emptyText}
          </text>
        ) : (
          rows.map((row, i) => {
            const y = ROW_TOP + i * ROW_HEIGHT;
            const scoreXPos = plotX + scale.offset(row.t_score);
            const barX = Math.min(zeroX, scoreXPos);
            const barW = Math.max(1, Math.abs(scoreXPos - zeroX));
            const color = row.t_score >= 0 ? POSITIVE : NEGATIVE;
            const name = isJa ? row.name.ja : row.name.en;
            return (
              <>
                {i % 2 === 1 && (
                  <rect x={PAD} y={y} width={width - PAD * 2} height={ROW_HEIGHT} fill={STRIPE} />
                )}
                <text x={PAD + 36} y={y + 14} text-anchor="end" font-size="12" fill={MUTED}>
                  {row.rank}
                </text>
                <text x={NAME_X} y={y + 14} font-size="12" fill={INK}>
                  {name}
                </text>
                <rect
                  x={barX.toFixed(1)}
                  y={y + 4}
                  width={barW.toFixed(1)}
                  height={ROW_HEIGHT - 8}
                  rx="2"
                  fill={color}
                />
                <text x={scoreX + SCORE_WIDTH} y={y + 14} text-anchor="end" font-size="12" fill={INK}>
                  {row.t_score.toFixed(2)}
                </text>
                <text x={valueX + VALUE_WIDTH} y={y + 14} text-anchor="end" font-size="12" fill={INK}>
                  {meta.format(row)}
                </text>
              </>
            );
          })
        )}

        <line x1={zeroX.toFixed(1)} y1="88" x2={zeroX.toFixed(1)} y2={lastY} stroke={INK} stroke-opacity="0.35" />
        <text x={plotX} y={lastY + 16} font-size="10" fill={MUTED}>
          {scale.low.toFixed(0)}
        </text>
        <text x={plotX + PLOT_WIDTH} y={lastY + 16} text-anchor="end" font-size="10" fill={MUTED}>
          {scale.high.toFixed(0)}
        </text>
      </g>
    </svg>
  );
}

export function renderChart(
  key: ChartKey,
  rows: BaseRankedUniversity[],
  language: Language = "ja_JP",
): ChartPayload {
  return {
    contentType: "image/svg+xml; charset=utf-8",
    body: ChartSvg({ chartKey: key, rows, language }).toString(),
  };
}
