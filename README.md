# National Universities Elevation T-Score API

A Cloudflare Worker written in Rust that serves a snapshot of Japanese national
universities, their campuses, coordinates, and elevations. It also ranks
universities by the elevation of their headquarters campus as a T-score and can
render that ranking as a PNG chart.

The deployment configuration targets `https://nat.univ.nikomaru.dev` with a
Cloudflare custom domain. This README documents the API and deployment contract;
it does not assert that a production deployment is currently live. Check the
GitHub Actions run and the endpoint itself for current deployment status.

All endpoints are read-only, require no authentication, accept `GET` only, and
return either JSON or PNG.

## Endpoints

| Endpoint | Response | Purpose |
| --- | --- | --- |
| `GET /raw_data.json` | `application/json` | The bundled dataset, unchanged |
| `GET /t-score` | `application/json` | Headquarters-campus elevation ranking |
| `GET /t-score?top=N` | `application/json` | First `N` entries of the ranking |
| `GET /image/t-score` | `image/png` | Bar chart of the full ranking |
| `GET /image/t-score?top=N` | `image/png` | Bar chart of the first `N` entries |
| `GET /stats` | `application/json` | Dataset counts and elevation statistics |

The intended public base URL is:

```
https://nat.univ.nikomaru.dev
```

### `GET /raw_data.json`

Returns the exact JSON snapshot compiled into the Worker at build time, with
`Content-Type: application/json`. It is a static response; changing the dataset
requires rebuilding and redeploying the Worker.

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

Without `top`, the response contains every university. With `?top=N`, it
contains the first `N` entries. If `N` is greater than the number of
universities, the full ranking is returned.

### `GET /image/t-score`

Returns the same ranking as `/t-score` as a PNG bar chart
(`Content-Type: image/png`). Each row shows rank, English university name,
T-score, and headquarters elevation in metres. The bars represent T-scores.
The route accepts the same optional `top` query parameter as `/t-score`;
without it, all universities are drawn.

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

## Query parameter and errors

`top` is optional and applies only to `/t-score` and `/image/t-score`. It is
ignored by `/raw_data.json` and `/stats`.

Valid:

- `?top=5`
- `?top=002` — leading zeros are accepted and mean `2`.
- Other query parameters are ignored, for example `?foo=bar`.
- `top` larger than the ranking length returns the whole ranking.

Invalid:

- Missing value: `?top=`
- Zero: `?top=0`
- Sign or fraction: `?top=-1`, `?top=+1`, `?top=1.5`
- Whitespace or non-ASCII digits: `?top=%201`, `?top=１`
- Repeated parameter: `?top=2&top=3`

An invalid `top` returns `400 Bad Request`. Unknown paths return `404`. A
non-`GET` request to a known endpoint returns `405` with `Allow: GET`.

Error bodies are JSON:

```json
{ "error": "top must be a single positive integer" }
```

| Status | Body |
| --- | --- |
| `400` | `{"error":"top must be a single positive integer"}` |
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

If you redistribute the dataset or a derived ranking, preserve the applicable
attributions and license notices. Do not describe the dataset as public-domain
or apply the source code's terms to it.

### Source code

The repository's Rust source code is separate from the dataset and its upstream
sources. No open-source license is granted for the source code unless a
`LICENSE` file is present in the repository; the data licenses above are not a
code license. Likewise, a code license does not override the upstream data
terms.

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
