# National Universities Elevation T-Score API

A Cloudflare Worker written in Rust that serves a snapshot of Japanese national
universities, their campuses, coordinates, and elevations. It also ranks
universities by the elevation of their headquarters campus as a T-score and can
render that ranking as a PNG chart.

The deployment configuration targets `https://nat.univ.nikomaru.dev` with a
Cloudflare custom domain. This README documents the API and deployment contract;
it does not assert that a production deployment is currently live. Check the
GitHub Actions run and the endpoint itself for current deployment status.

The API is read-only and requires no authentication. Its data endpoints return
JSON or PNG. The root redirects to the [interactive Scalar reference](https://nat.univ.nikomaru.dev/scalar),
which loads [the OpenAPI document](https://nat.univ.nikomaru.dev/openapi.json).

## Endpoints

| Endpoint | Response | Purpose |
| --- | --- | --- |
| `GET /raw_data.json?university=ID` | `application/json` | One university record, including all campuses |
| `GET /t-score` | `application/json` | Headquarters-campus elevation ranking |
| `GET /t-score?top=N` | `application/json` | First `N` entries of the ranking |
| `GET /t-score?university=ID` | `application/json` | One university's nationwide ranking record, in a one-element array |
| `GET /image/t-score` | `image/png` | Bar chart of the full ranking |
| `GET /image/t-score?top=N` | `image/png` | Bar chart of the first `N` entries |
| `GET /image/t-score?university=ID` | `image/png` | Bar chart showing one university's nationwide ranking record |
| `GET /stats` | `application/json` | Dataset counts and elevation statistics |
| `GET /precipitation` | `application/json` | 2026 annual precipitation ranking (supports `top`, `university`, `language`) |
| `GET /image/precipitation` | `image/png` | Bar chart of the 2026 annual precipitation ranking (supports `top`, `university`, `language`) |
| `GET /precipitation/stats` | `application/json` | Dataset counts and 2026 annual precipitation statistics |
| `GET /campus-count` | `application/json` | Campus count ranking including domestic satellite campuses (supports `top`, `university`, `language`) |
| `GET /image/campus-count` | `image/png` | Bar chart of the campus count ranking including domestic satellite campuses (supports `top`, `university`, `language`) |
| `GET /campus-count/stats` | `application/json` | Dataset counts and campus count statistics including base/satellite breakdown |
| `GET /area` | `application/json` | Total land area ranking (supports `top`, `university`, `language`) |
| `GET /image/area` | `image/png` | Bar chart of the total land area ranking (supports `top`, `university`, `language`) |
| `GET /area/stats` | `application/json` | Dataset counts and total land area statistics |
| `GET /coastline-distance` | `application/json` | Distance to coastline ranking, farthest first (supports `top`, `university`, `language`) |
| `GET /image/coastline-distance` | `image/png` | Bar chart of the coastline distance ranking (supports `top`, `university`, `language`) |
| `GET /coastline-distance/stats` | `application/json` | Dataset counts and coastline distance statistics |

The intended public base URL is:

```
https://nat.univ.nikomaru.dev
```

Returns the exact JSON snapshot compiled into the Worker at build time. Add
`?university=ID` to return one university object directly, including all its
campuses and their source data; without the parameter, the response shape is
unchanged. For example:

```text
https://nat.univ.nikomaru.dev/raw_data.json?university=shinshu-university
```

The response uses `Content-Type: application/json`. It is static; changing the
dataset requires rebuilding and redeploying the Worker. An unknown or empty ID
returns `404`; a repeated `university` parameter returns `400`.

Top-level shape:

```json
{
  "schema_version": "1.0.0",
  "source": {
    "title": "...",
    "url": "...",
    "workbook_url": "...",
    "campus_scope": "...",
    "coordinate_method": "...",
    "coordinate_attribution": [
      { "title": "...", "url": "...", "license": "CC BY 4.0" }
    ],
    "elevation_url": "..."
  },
  "universities": []
}
```

Each university has:

- `id` — stable identifier.
- `name.ja`, `name.en` — Japanese and English names.
- `headquarters_campus_id` — the `id` of the campus used as the headquarters.
- `campuses` — every recorded campus for that university.

Each campus has:

- `id` and optional `name` (`ja`/`en`; `name` can be `null` when no distinct
  campus name is documented).
- `location` — `prefecture`, `city`, and `address`.
- `coordinates` — `latitude` and `longitude` in decimal degrees.
- `elevation_m` — terrain elevation in metres at that coordinate.
- `sources` — per-campus provenance: `location_url`, `coordinates_url`,
  `coordinate_method`, and `elevation_dataset`.

### `GET /t-score`

Returns a JSON array. Each element describes one university, using the campus
identified by `headquarters_campus_id`:

```json
[
  {
    "rank": 1,
    "university_id": "shinshu-university",
    "name": {
      "ja": "信州大学",
      "en": "Shinshu University"
    },
    "headquarters_campus_id": "matsumoto",
    "location": {
      "prefecture": "長野県",
      "city": "松本市",
      "address": "長野県松本市旭3-1-1"
    },
    "coordinates": {
      "latitude": 36.2501438,
      "longitude": 137.9789936
    },
    "elevation_m": 619.7,
    "t_score": 115.3261685591708
  }
]
```

The example values above are from the bundled snapshot. Ranking rules:

- Only headquarters campuses are ranked; other campuses are not included.
- Sorted by `elevation_m` descending.
- Equal elevations are ordered by `university_id` ascending.
- `rank` is ordinal (`1..N`). Equal elevations receive consecutive ranks in
  `university_id` order; there are no duplicate ranks.
- `t_score` is not clamped and is not restricted to `0..100`.

Without `top` or `university`, the response contains every university. Both
ranking endpoints accept the same [query parameters](#query-parameters-and-errors).
Explicitly passing `language` adds a string `display_name` to each record:
`name.ja` for `ja_JP` or `name.en` for `en_US`. The bilingual `name` and all
other fields are preserved. Without `language`, `display_name` is omitted.

### `GET /image/t-score`

Returns the same ranking as `/t-score` as a PNG bar chart
(`Content-Type: image/png`). Each row shows rank, university name, T-score,
and headquarters elevation in metres. The bars represent T-scores. The chart
defaults to Japanese; `language=ja_JP` selects Japanese explicitly and
`language=en_US` selects English. The HTTP response uses the standard
`Content-Language: ja-JP` or `Content-Language: en-US` language tag.
The hyphenated tags are not accepted as query values.

#### Example: Shinshu University

- [Shinshu University ranking record (JSON)](https://nat.univ.nikomaru.dev/t-score?university=shinshu-university)
- [Shinshu University ranking record with Japanese `display_name` (JSON)](https://nat.univ.nikomaru.dev/t-score?university=shinshu-university&language=ja_JP)
- [Shinshu University chart in Japanese (PNG)](https://nat.univ.nikomaru.dev/image/t-score?university=shinshu-university)
- [Shinshu University chart in English (PNG)](https://nat.univ.nikomaru.dev/image/t-score?university=shinshu-university&language=en_US)
- [Top five universities (PNG)](https://nat.univ.nikomaru.dev/image/t-score?top=5)

### `GET /stats`

Returns one JSON object. `highest` and `lowest` are full ranking records, using
the same fields as elements of `/t-score`.

```json
{
  "schema_version": "1.0.0",
  "university_count": 85,
  "campus_count": 205,
  "headquarters_count": 85,
  "mean_elevation_m": 68.20588235294117,
  "population_stddev_m": 84.42162303572563,
  "highest": { "rank": 1, "elevation_m": 619.7, "...": "..." },
  "lowest": { "rank": 85, "elevation_m": 1.8, "...": "..." }
}
```

The counts and statistics above reflect the bundled snapshot. They are
computed from headquarters-campus elevations, not from every campus or from
campus-average elevations. `population_stddev_m` is the population standard
deviation (dividing by `N`), not the sample standard deviation.

The `...` entries in the abbreviated example stand for the remaining record
fields shown in the `/t-score` example; the real response contains no
placeholder fields.

## T-score formula

For each university `i`, let `x_i` be the elevation of its headquarters campus
in metres. With `N` universities:

```
mean = (1 / N) * sum(x_i)
stddev = sqrt((1 / N) * sum((x_i - mean)^2))
t_score_i = 50 + 10 * (x_i - mean) / stddev
```

`stddev` is the population standard deviation. If every headquarters campus has
the same elevation (`stddev == 0`), every university receives a T-score of
`50`.

This is a conventional T-score: a score of 50 is the mean, and a difference of
10 points is one standard deviation. No other factor — campus area, number of
campuses, student population, or building height — enters the calculation.

## Query parameters and errors

The following optional parameters apply to `/t-score` and `/image/t-score`.
`/raw_data.json` accepts only `university`; `/stats` ignores query parameters.
Unrecognized query parameters are ignored.

| Parameter | Accepted values and behavior |
| --- | --- |
| `top` | A positive integer written with ASCII digits. Leading zeros are accepted (`top=002` means `2`). Returns the first `N` records, or the full ranking if `N` is larger than the ranking. Empty values, zero, signs, fractions, whitespace, and non-ASCII digits return `400`. |
| `university` | On ranking endpoints, an exact, case-sensitive `university_id` (the `id` in `/raw_data.json`) selects its nationwide ranking record. On `/raw_data.json`, returns the university object directly, including all campuses. Unknown or empty IDs return `404`. |
| `language` | Ranking endpoints only: exact `ja_JP` (Japanese) or `en_US` (English). Empty or unsupported values return `400`. PNG defaults to Japanese. |

Each parameter can appear at most once. Repeating one or combining `top` with
`university` returns `400`. `language` can be combined with either filter.

Error bodies are JSON:

```json
{ "error": "top must be a single positive integer" }
```

| Status | Body |
| --- | --- |
| `400` | `{"error":"top must be a single positive integer"}` |
| `400` | `{"error":"university must be supplied at most once"}` |
| `400` | `{"error":"top and university cannot be combined"}` |
| `400` | `{"error":"language must be a single supported locale (ja_JP or en_US)"}` |
| `404` | `{"error":"University not found"}` |
| `404` | `{"error":"Not found"}` |
| `405` | `{"error":"Method not allowed"}` (with `Allow: GET`) |
| `500` | `{"error":"Internal server error"}` |

For a `405`, the correct request path still matters: a non-`GET` request to an
unknown path returns `404`, and paths are matched exactly (for example,
`/t-score/` is not a route).

## Data sources and accuracy

The bundled snapshot records its own provenance under `source` and under each
campus's `sources` object. In summary:

- University names and locations come from the Ministry of Education, Culture,
  Sports, Science and Technology (MEXT) publication
  [令和7年度全国大学一覧](https://www.mext.go.jp/a_menu/koutou/ichiran/mext_00050.html).
- Campus coordinates come from the Ministry of Land, Infrastructure, Transport
  and Tourism (MLIT) National Land Numerical Information school dataset,
  [P29 for FY2023](https://nlftp.mlit.go.jp/ksj/gml/datalist/KsjTmplt-P29-2023.html),
  supplemented with OpenStreetMap data and university-published campus
  information where needed.
- Elevations are sampled from the Geospatial Information Authority of Japan
  (GSI) elevation service at the recorded coordinate. The dataset records the
  source DEM per campus in `sources.elevation_dataset`.

Coordinate accuracy varies by `sources.coordinate_method`:

| Value | Meaning |
| --- | --- |
| `mapped_site` | The facility's reference point (a mapped site/POI). |
| `address_match` | The representative point returned for the address. |
| `partial_address` | A representative point for a block or street when the house number or address did not match exactly. |

The elevation is the terrain surface elevation at that single coordinate, not
the average elevation of the campus, and not a building height. A reference
point may lie at a campus entrance, an administration building, or another
documented representative location, so it need not be the geometric centre of
the campus. The recorded coordinate is suitable for ranking and approximate
location display, not for surveying, navigation, or property boundaries.

The dataset merges campus sub-areas and departments in principle and excludes
standalone affiliated schools, dormitories, and partner institutions. See
`source.campus_scope` in `/raw_data.json` for the authoritative description of
what is included.

## Licensing

Code and data are licensed separately. The data licenses and attributions below
do not apply to the Rust source code, and the data is not relicensed under any
code license.

### Dataset and source data

- **MLIT school data (P29, FY2023):** CC BY 4.0. The dataset is a modified
  adaptation. Attribution:
  「国土交通省「国土数値情報（学校データ）」2023年度版を加工」
  (Ministry of Land, Infrastructure, Transport and Tourism, *National Land
  Numerical Information (School Data)*, FY2023, modified).
  License: <https://creativecommons.org/licenses/by/4.0/>.
- **OpenStreetMap:** © OpenStreetMap contributors. OSM-derived content is
  subject to the Open Database License (ODbL) and the OSM attribution
  requirements: <https://www.openstreetmap.org/copyright>.
- **MEXT university list:** used as a source for names and locations. MEXT
  material remains subject to MEXT's own terms; this project does not relicense
  it. Consult the linked MEXT page and workbook for those terms.
- **GSI elevation data:** elevation values were obtained from the GSI elevation
  service. GSI's terms apply to those values. See
  <https://maps.gsi.go.jp/development/elevation_s.html>.
- **Open-Meteo Historical Weather API (2026 annual precipitation):** CC BY 4.0.
  Attribution: "Weather data by Open-Meteo.com".
  License: <https://creativecommons.org/licenses/by/4.0/>.
  Snapshot stored in `precipitation-2026.json` (generated by
  `scripts/fetch-precipitation.py` from `daily.precipitation_sum` for
  `2026-01-01` to `2026-12-31` in `Asia/Tokyo`).
- **NIAD University Basic Information (total land area):**
  大学改革支援・学位授与機構「大学基本情報」(20) 学校施設 `3_土地_計`
  (FY2026 `2026_20go.xlsx`, with FY2025 `2025_20go.xlsx` fallback for Ehime University
  which is absent from the FY2026 sheet). Snapshot stored in `land-area-2026.json`.
- **Natural Earth 10m Coastline (distance to coastline):** Public Domain.
  Haversine point-to-segment distance from each headquarters campus coordinate
  to the nearest coastline segment in `ne_10m_coastline.geojson`, generated by
  `scripts/compute-coastline-distance.py` and stored in `coastline-distance.json`.

If you redistribute the dataset or a derived ranking, preserve the applicable
attributions and license notices. Do not describe the dataset as public-domain
or apply the source code's terms to it.

### Source code

The repository's Rust source code is separate from the dataset and its upstream
sources. No open-source license is granted for the source code unless a
`LICENSE` file is present in the repository; the data licenses above are not a
code license. Likewise, a code license does not override the upstream data
terms.

### Chart font

The Japanese chart embeds a [subset](assets/NotoSansJP-subset.ttf) of
[Noto Sans JP from Google Fonts](https://github.com/google/fonts/tree/295d98a7a0c17c68f1341eaeea354e7960ea70d3/ofl/notosansjp),
distributed under the [SIL Open Font License 1.1](assets/OFL.txt).

## Local development

Prerequisites:

- A stable Rust toolchain with the `wasm32-unknown-unknown` target.
- [`worker-build`](https://github.com/cloudflare/workers-rs) **0.9.0**, the
  version used by CI, installed with Cargo.
- Node.js **24 LTS** with npm.

Install the pinned JavaScript tooling:

```sh
rustup target add wasm32-unknown-unknown
cargo install worker-build --version "=0.9.0" --locked
npm ci
```

`npm ci` installs the repository's locked dependencies, including the
Cloudflare command-line tool `cf` **1.0.0-rc.7**. No global Cloudflare CLI
installation is required.

Run the native tests, build the Worker, and validate the deployment:

```sh
cargo test --locked
npm run build
npm run deploy:dry-run
```

`npm run build` compiles the Rust Worker with `worker-build --release` and
produces the packaged prebuilt output consumed by `cf`. The `deploy:dry-run`
script exercises the production deployment path without deploying.

A local runtime or preview command is not documented yet.

The custom domain requires `nikomaru.dev` to be an active zone in the
Cloudflare account used for deployment. There is no `workers.dev` fallback URL
in the project configuration.

## Deployment with GitHub Actions

Deployment is automated by GitHub Actions; manual deployment is not required.
`.github/workflows/cloudflare.yml` validates pull requests and pushes to
`main`, and deploys only from `main` in the Nlkomaru-owned repository,
including manual `workflow_dispatch` runs. The workflow uses Node.js 24 LTS,
installs the locked dependencies with `npm ci`, and deploys with:

```sh
npm run deploy
```

The workflow uses the shared Cloudflare credentials from
[`Nlkomaru/secret-manager`](https://github.com/Nlkomaru/secret-manager),
obtained through GitHub OIDC. The configuration names are:

| Name | Purpose |
| --- | --- |
| `CLOUDFLARE_ACCOUNT_ID` | Cloudflare account that owns the Worker and the `nikomaru.dev` zone |
| `CLOUDFLARE_API_TOKEN` | Token authorizing the Worker deployment |

These values are supplied by the shared OIDC-backed secret setup. No manually
created repository secret is required. Never commit their values, place them in
tracked configuration, or print them in workflow logs.

A successful workflow publishes the Worker to the custom domain
`nat.univ.nikomaru.dev`. The presence of configuration in this repository is
not evidence that the latest workflow succeeded or that the domain is currently
serving the latest build.
