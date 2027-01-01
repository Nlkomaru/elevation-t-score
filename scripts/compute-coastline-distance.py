#!/usr/bin/env python3
"""Compute distance (km) from each headquarters campus to the nearest coastline segment.

Uses Natural Earth 10m Coastline (ne_10m_coastline.geojson, Public Domain) and computes
point-to-segment distance on a local equirectangular projection refined with Haversine.
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE_PATH = ROOT / "national-universities.json"
OUTPUT_PATH = ROOT / "coastline-distance.json"
SOURCE_URL = "https://github.com/nvkelso/natural-earth-vector/blob/master/geojson/ne_10m_coastline.geojson"

EARTH_RADIUS_KM = 6371.0088
# Bounding box covering Japan and nearby coastlines (with margin).
MIN_LON, MAX_LON = 122.0, 154.0
MIN_LAT, MAX_LAT = 23.0, 47.0


def haversine_km(lat1: float, lon1: float, lat2: float, lon2: float) -> float:
    p1, p2 = math.radians(lat1), math.radians(lat2)
    dp = p2 - p1
    dl = math.radians(lon2 - lon1)
    a = (
        math.sin(dp / 2.0) ** 2
        + math.cos(p1) * math.cos(p2) * math.sin(dl / 2.0) ** 2
    )
    return 2.0 * EARTH_RADIUS_KM * math.asin(min(1.0, math.sqrt(a)))


def point_to_segment_km(
    lat: float, lon: float, lat1: float, lon1: float, lat2: float, lon2: float
) -> tuple[float, float, float]:
    """Return (distance_km, closest_lat, closest_lon) on segment (lat1,lon1)-(lat2,lon2)."""
    cos_lat = math.cos(math.radians(lat))
    ax, ay = (lon1 - lon) * cos_lat, lat1 - lat
    bx, by = (lon2 - lon) * cos_lat, lat2 - lat
    dx, dy = bx - ax, by - ay
    seg_len_sq = dx * dx + dy * dy
    if seg_len_sq == 0.0:
        t = 0.0
    else:
        t = -(ax * dx + ay * dy) / seg_len_sq
        t = 0.0 if t < 0.0 else (1.0 if t > 1.0 else t)
    clat = lat1 + t * (lat2 - lat1)
    clon = lon1 + t * (lon2 - lon1)
    return haversine_km(lat, lon, clat, clon), clat, clon


def extract_japan_segments(geojson_path: Path) -> list[tuple[float, float, float, float]]:
    data = json.loads(geojson_path.read_text(encoding="utf-8"))
    segments: list[tuple[float, float, float, float]] = []

    def add_line(coords: list[list[float]]) -> None:
        for i in range(len(coords) - 1):
            lon1, lat1 = coords[i][0], coords[i][1]
            lon2, lat2 = coords[i + 1][0], coords[i + 1][1]
            if (
                max(lon1, lon2) < MIN_LON
                or min(lon1, lon2) > MAX_LON
                or max(lat1, lat2) < MIN_LAT
                or min(lat1, lat2) > MAX_LAT
            ):
                continue
            segments.append((lat1, lon1, lat2, lon2))

    for feature in data["features"]:
        geom = feature.get("geometry")
        if not geom:
            continue
        gtype = geom["type"]
        if gtype == "LineString":
            add_line(geom["coordinates"])
        elif gtype == "MultiLineString":
            for line in geom["coordinates"]:
                add_line(line)

    return segments


def main() -> int:
    if len(sys.argv) < 2:
        print(
            "Usage: compute-coastline-distance.py <ne_10m_coastline.geojson>",
            file=sys.stderr,
        )
        return 2

    geojson_path = Path(sys.argv[1])
    segments = extract_japan_segments(geojson_path)
    if not segments:
        raise RuntimeError("No coastline segments found in Japan bounding box")
    print(f"Loaded {len(segments)} coastline segments around Japan")

    source = json.loads(SOURCE_PATH.read_text(encoding="utf-8"))
    records = []
    for uni in source["universities"]:
        hq_id = uni["headquarters_campus_id"]
        hq = next(c for c in uni["campuses"] if c["id"] == hq_id)
        lat = hq["coordinates"]["latitude"]
        lon = hq["coordinates"]["longitude"]

        best_dist = float("inf")
        best_pt = (0.0, 0.0)
        for lat1, lon1, lat2, lon2 in segments:
            # Quick degree bounding-box prune (~2 deg covers >170 km).
            if (
                abs((lat1 + lat2) * 0.5 - lat) > 2.5
                or abs((lon1 + lon2) * 0.5 - lon) > 3.0
            ):
                continue
            dist, clat, clon = point_to_segment_km(lat, lon, lat1, lon1, lat2, lon2)
            if dist < best_dist:
                best_dist = dist
                best_pt = (clat, clon)

        records.append(
            {
                "university_id": uni["id"],
                "headquarters_campus_id": hq_id,
                "coastline_distance_km": round(best_dist, 2),
                "nearest_coast_coordinates": {
                    "latitude": round(best_pt[0], 6),
                    "longitude": round(best_pt[1], 6),
                },
            }
        )

    output = {
        "schema_version": "1.0.0",
        "source": {
            "title": "Natural Earth 10m Coastline (ne_10m_coastline)",
            "url": SOURCE_URL,
            "license": "Public Domain",
            "method": "本部キャンパスの緯度・経度から Natural Earth 10m Coastline の日本周辺海岸線線分への最短距離（Haversine 球面距離、km、小数第2位に丸め）を算出。",
            "attribution": "Made with Natural Earth. Free vector and raster map data @ naturalearthdata.com.",
        },
        "universities": records,
    }
    OUTPUT_PATH.write_text(
        json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(f"Wrote {OUTPUT_PATH.name} ({len(records)} universities)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
