#!/usr/bin/env python3
"""Extract 2026 total land area (m^2) for every national university from NIAD 2026_20go.xlsx.

Falls back to a secondary workbook (e.g. 2025_20go.xlsx) for universities missing from
the primary sheet, recording data_year per entry.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import openpyxl

ROOT = Path(__file__).resolve().parent.parent
SOURCE_PATH = ROOT / "national-universities.json"
OUTPUT_PATH = ROOT / "land-area-2026.json"
NIAD_PAGE_URL = "https://portal.niad.ac.jp/ptrt/r08.html"
XLSX_URL = "https://portal.niad.ac.jp/ptrt/xlsx2/R08/2026_20go.xlsx"
FALLBACK_XLSX_URL = "https://portal.niad.ac.jp/ptrt/xlsx2/R07/2025_20go.xlsx"
YEAR = 2026


def load_rows(xlsx_path: Path, data_year: int) -> dict[str, dict]:
    wb = openpyxl.load_workbook(xlsx_path, data_only=True, read_only=True)
    ws = wb.active
    by_name: dict[str, dict] = {}
    for row in ws.iter_rows(min_row=5, values_only=True):
        if not row or row[2] is None:
            continue
        school_code = str(row[1]).strip() if row[1] is not None else ""
        name = str(row[2]).strip()
        total_m2 = row[10]  # Column K: 3_土地_計
        if total_m2 is None:
            continue
        by_name[name] = {
            "school_code": school_code,
            "name_ja": name,
            "total_area_m2": int(round(float(total_m2))),
            "data_year": data_year,
        }
    return by_name


def main() -> int:
    if len(sys.argv) < 2:
        print(
            "Usage: fetch-land-area.py <2026_20go.xlsx> [2025_20go.xlsx]",
            file=sys.stderr,
        )
        return 2

    primary = load_rows(Path(sys.argv[1]), YEAR)
    fallback = load_rows(Path(sys.argv[2]), YEAR - 1) if len(sys.argv) > 2 else {}

    source = json.loads(SOURCE_PATH.read_text(encoding="utf-8"))
    universities = source["universities"]
    records = []
    missing = []
    fallback_used = []
    for uni in universities:
        name_ja = uni["name"]["ja"]
        hit = primary.get(name_ja)
        if hit is None:
            hit = fallback.get(name_ja)
            if hit is not None:
                fallback_used.append((uni["id"], name_ja, hit["data_year"]))
        if hit is None:
            missing.append((uni["id"], name_ja))
            continue
        records.append(
            {
                "university_id": uni["id"],
                "school_code": hit["school_code"],
                "area_m2": hit["total_area_m2"],
                "data_year": hit["data_year"],
            }
        )

    if missing:
        print(f"Missing {len(missing)} universities:", missing, file=sys.stderr)
        return 1

    output = {
        "schema_version": "1.0.0",
        "year": YEAR,
        "source": {
            "title": "令和8年度（2026年度）大学基本情報（(20) 学校施設）",
            "page_url": NIAD_PAGE_URL,
            "workbook_url": XLSX_URL,
            "fallback_workbook_url": FALLBACK_XLSX_URL,
            "fallback_note": "2026年度表に未掲載の愛媛大学のみ令和7年度（2025年度）同表の値を採用（data_year=2025）。",
            "column": "3_土地_計（学校土地の用途別面積（㎡）計）",
            "unit": "m2",
            "method": "独立行政法人大学改革支援・学位授与機構「大学基本情報」2026年度 (20) 学校施設の「3_土地_計」（校舎・運動場・附属病院・附置研究所・附属研究施設・寄宿舎・その他を含む保有土地面積の合計、㎡）を抽出。",
            "attribution": "大学改革支援・学位授与機構「大学基本情報」（令和8年度・一部令和7年度）を加工",
        },
        "universities": records,
    }
    OUTPUT_PATH.write_text(
        json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(f"Wrote {OUTPUT_PATH.name} ({len(records)} universities)")
    if fallback_used:
        print("Fallback used:", fallback_used)
    return 0


if __name__ == "__main__":
    sys.exit(main())
