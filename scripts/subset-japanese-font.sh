#!/usr/bin/env bash
# Rebuild assets/NotoSansJP-subset.ttf from the pinned Google Fonts release.
# Requires: curl, jq, uv (https://docs.astral.sh/uv/).
set -euo pipefail

repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$repo_root"

fonttools_version=4.60.2
commit=295d98a7a0c17c68f1341eaeea354e7960ea70d3
base="https://raw.githubusercontent.com/google/fonts/$commit/ofl/notosansjp"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir -p assets
curl -fsSL "$base/NotoSansJP%5Bwght%5D.ttf" -o "$work/source.ttf"
curl -fsSL "$base/OFL.txt" -o assets/OFL.txt

# Every committed Japanese name, including campus names.
jq -j '.. | objects | .name? | objects | .ja? | strings' \
  national-universities.json > "$work/names.txt"

# Chart labels and other Japanese UI copy that is not in the data file.
printf '%s' '国立大学本部標高偏差値順位学校名大学ランキング平均標準偏差全国件一覧東京科学統合メートル（）：−・なし該当全校グラフスケール。大学の標高ランキング標高の偏差値（平均50、標準偏差10）偏差値の目盛り該当する大学なし2026年間降水量キャンパス数保有土地総面積海岸線からの距離' \
  >> "$work/names.txt"

uvx --from "fonttools==$fonttools_version" fonttools varLib.instancer \
  "$work/source.ttf" wght=400 --static --update-name-table \
  --no-recalc-timestamp -o "$work/regular.ttf"

uvx --from "fonttools==$fonttools_version" pyftsubset "$work/regular.ttf" \
  --text-file="$work/names.txt" \
  --unicodes=U+0020-007E \
  --no-ignore-missing-unicodes \
  --layout-features='' \
  --no-hinting \
  --name-IDs='0,1,2,3,4,5,6,13,14' \
  --no-recalc-timestamp \
  --output-file=assets/NotoSansJP-subset.ttf
