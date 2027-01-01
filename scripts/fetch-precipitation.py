#!/usr/bin/env python3
"""Fetch 2026 annual precipitation for every headquarters campus via Open-Meteo."""

from __future__ import annotations

import json
import sys
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE_PATH = ROOT / "national-universities.json"
OUTPUT_PATH = ROOT / "precipitation-2026.json"
API_URL = "https://archive-api.open-meteo.com/v1/archive"
YEAR = 2026
START_DATE = f"{YEAR}-01-01"
END_DATE = f"{YEAR}-12-31"
TIMEZONE = "Asia/Tokyo"
BATCH_SIZE = 20


def fetch_batch(coords: list[tuple[float, float]]) -> list[dict]:
    params = urllib.parse.urlencode(
        {
            "latitude": ",".join(f"{lat:.7f}" for lat, _ in coords),
            "longitude": ",".join(f"{lon:.7f}" for _, lon in coords),
            "start_date": START_DATE,
            "end_date": END_DATE,
            "daily": "precipitation_sum",
            "timezone": TIMEZONE,
        }
    )
    url = f"{API_URL}?{params}"
    req = urllib.request.Request(url, headers={"User-Agent": "national-universities-api"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        payload = json.loads(resp.read().decode("utf-8"))
    return payload if isinstance(payload, list) else [payload]


def main() -> int:
    source = json.loads(SOURCE_PATH.read_text(encoding="utf-8"))
    universities = source["universities"]

    hq_entries = []
    for uni in universities:
        hq_id = uni["headquarters_campus_id"]
        hq = next(c for c in uni["campuses"] if c["id"] == hq_id)
        hq_entries.append(
            {
                "university_id": uni["id"],
                "headquarters_campus_id": hq_id,
                "latitude": hq["coordinates"]["latitude"],
                "longitude": hq["coordinates"]["longitude"],
            }
        )

    records: dict[str, dict] = {}
    for offset in range(0, len(hq_entries), BATCH_SIZE):
        batch = hq_entries[offset : offset + BATCH_SIZE]
        results = fetch_batch([(e["latitude"], e["longitude"]) for e in batch])
        if len(results) != len(batch):
            raise RuntimeError(
                f"Expected {len(batch)} results at offset {offset}, got {len(results)}"
            )
        for entry, result in zip(batch, results):
            daily = result["daily"]
            times = daily["time"]
            values = daily["precipitation_sum"]
            if len(times) != 365 or times[0] != START_DATE or times[-1] != END_DATE:
                raise RuntimeError(
                    f"Unexpected date range for {entry['university_id']}: "
                    f"{len(times)} days ({times[0]}..{times[-1]})"
                )
            null_count = sum(1 for v in values if v is None)
            if null_count != 0:
                raise RuntimeError(
                    f"Found {null_count} null precipitation values for {entry['university_id']}"
                )
            total_mm = round(sum(values), 1)
            records[entry["university_id"]] = {
                "university_id": entry["university_id"],
                "headquarters_campus_id": entry["headquarters_campus_id"],
                "precipitation_mm": total_mm,
                "grid_coordinates": {
                    "latitude": result["latitude"],
                    "longitude": result["longitude"],
                },
            }
        print(f"Fetched {min(offset + BATCH_SIZE, len(hq_entries))}/{len(hq_entries)}")

    output = {
        "schema_version": "1.0.0",
        "year": YEAR,
        "period": {
            "start_date": START_DATE,
            "end_date": END_DATE,
            "timezone": TIMEZONE,
        },
        "source": {
            "title": "Open-Meteo Historical Weather API (daily precipitation_sum)",
            "url": "https://open-meteo.com/en/docs/historical-weather-api",
            "api_url": API_URL,
            "variable": "daily.precipitation_sum",
            "unit": "mm",
            "method": "本部キャンパスの緯度・経度を Open-Meteo Archive API に渡し、Asia/Tokyo 基準の 2026-01-01〜2026-12-31 の日別降水量を合算（小数第1位に丸め）。",
            "attribution": "Weather data by Open-Meteo.com",
            "license": "CC BY 4.0",
            "license_url": "https://creativecommons.org/licenses/by/4.0/",
        },
        "universities": [records[e["university_id"]] for e in hq_entries],
    }
    OUTPUT_PATH.write_text(
        json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(f"Wrote {OUTPUT_PATH.name} ({len(output['universities'])} universities)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
