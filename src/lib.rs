#[cfg(any(test, target_arch = "wasm32"))]
mod chart;
#[cfg(any(test, target_arch = "wasm32"))]
mod model;

#[cfg(any(test, target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Language {
    English,
    Japanese,
}

#[cfg(any(test, target_arch = "wasm32"))]
#[derive(Debug, Eq, PartialEq)]
struct RankingQuery<T> {
    selection: RankingSelection<T>,
    language: Option<Language>,
}

#[cfg(any(test, target_arch = "wasm32"))]
#[derive(Debug, Eq, PartialEq)]
enum RankingSelection<T> {
    Top(Option<usize>),
    University(T),
}

#[cfg(any(test, target_arch = "wasm32"))]
trait HasRankingIdentity {
    fn university_id(&self) -> &str;
    fn name(&self) -> &model::Name;
}

#[cfg(any(test, target_arch = "wasm32"))]
impl HasRankingIdentity for model::RankedUniversity {
    fn university_id(&self) -> &str {
        &self.university_id
    }

    fn name(&self) -> &model::Name {
        &self.name
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
impl HasRankingIdentity for model::PrecipitationRankedUniversity {
    fn university_id(&self) -> &str {
        &self.university_id
    }

    fn name(&self) -> &model::Name {
        &self.name
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
impl HasRankingIdentity for model::CampusCountRankedUniversity {
    fn university_id(&self) -> &str {
        &self.university_id
    }

    fn name(&self) -> &model::Name {
        &self.name
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
impl HasRankingIdentity for model::AreaRankedUniversity {
    fn university_id(&self) -> &str {
        &self.university_id
    }

    fn name(&self) -> &model::Name {
        &self.name
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
impl HasRankingIdentity for model::CoastlineDistanceRankedUniversity {
    fn university_id(&self) -> &str {
        &self.university_id
    }

    fn name(&self) -> &model::Name {
        &self.name
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
impl<T: AsRef<str>> RankingSelection<T> {
    fn rows<'a, R: HasRankingIdentity>(&self, all: &'a [R]) -> Option<&'a [R]> {
        match self {
            Self::Top(top) => Some(&all[..top.unwrap_or(all.len()).min(all.len())]),
            Self::University(id) => {
                let id = id.as_ref();
                all.iter()
                    .find(|row| row.university_id() == id)
                    .map(std::slice::from_ref)
            }
        }
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
fn parse_ranking_query<T: AsRef<str>>(
    query: impl IntoIterator<Item = (impl AsRef<str>, T)>,
) -> Result<RankingQuery<T>, &'static str> {
    const INVALID_TOP: &str = "top must be a single positive integer";
    const INVALID_LANGUAGE: &str = "language must be a single supported locale (ja_JP or en_US)";

    let mut top = None;
    let mut university = None;
    let mut language = None;
    for (key, value) in query {
        match key.as_ref() {
            "top" => {
                if top.is_some() {
                    return Err(INVALID_TOP);
                }
                top = Some(parse_top(value.as_ref()).ok_or(INVALID_TOP)?);
            }
            "university" => {
                if university.is_some() {
                    return Err("university must be supplied at most once");
                }
                university = Some(value);
            }
            "language" => {
                if language.is_some() {
                    return Err(INVALID_LANGUAGE);
                }
                language = Some(match value.as_ref() {
                    "en_US" => Language::English,
                    "ja_JP" => Language::Japanese,
                    _ => return Err(INVALID_LANGUAGE),
                });
            }
            _ => {}
        }
    }

    let selection = match (top, university) {
        (Some(_), Some(_)) => return Err("top and university cannot be combined"),
        (None, Some(id)) => RankingSelection::University(id),
        (top, None) => RankingSelection::Top(top),
    };
    Ok(RankingQuery {
        selection,
        language,
    })
}

#[cfg(any(test, target_arch = "wasm32"))]
fn parse_top(value: &str) -> Option<usize> {
    // Any value larger than usize::MAX is already larger than the dataset.
    let count = value.bytes().try_fold(0usize, |count, digit| {
        if !digit.is_ascii_digit() {
            return None;
        }
        Some(
            count
                .saturating_mul(10)
                .saturating_add(usize::from(digit - b'0')),
        )
    })?;
    (count > 0).then_some(count)
}

#[cfg(any(test, target_arch = "wasm32"))]
struct LocalizedRanking<'a, R> {
    rows: &'a [R],
    language: Language,
}

#[cfg(any(test, target_arch = "wasm32"))]
impl<R: HasRankingIdentity + serde::Serialize> serde::Serialize for LocalizedRanking<'_, R> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(serde::Serialize)]
        struct LocalizedRow<'a, R: serde::Serialize> {
            #[serde(flatten)]
            row: &'a R,
            display_name: &'a str,
        }

        serializer.collect_seq(self.rows.iter().map(|row| LocalizedRow {
            row,
            display_name: match self.language {
                Language::English => &row.name().en,
                Language::Japanese => &row.name().ja,
            },
        }))
    }
}

#[cfg(target_arch = "wasm32")]
mod cloudflare {
    use std::sync::LazyLock;

    use worker::{event, Context, Env, Error, Method, Request, Response, Result};

    use super::{
        chart,
        model::{
            AreaDataset, CampusCountDataset, CoastlineDistanceDataset, Dataset,
            PrecipitationDataset,
        },
        parse_ranking_query, Language, LocalizedRanking,
    };

    const RAW_DATA: &str = include_str!("../national-universities.json");
    const PRECIPITATION_DATA: &str = include_str!("../precipitation-2026.json");
    const AREA_DATA: &str = include_str!("../land-area-2026.json");
    const COASTLINE_DATA: &str = include_str!("../coastline-distance.json");
    const SATELLITE_DATA: &str = include_str!("../satellite-campuses.json");
    static DATASET: LazyLock<std::result::Result<Dataset, serde_json::Error>> =
        LazyLock::new(|| Dataset::from_json(RAW_DATA));
    static PRECIPITATION_DATASET: LazyLock<
        std::result::Result<PrecipitationDataset, serde_json::Error>,
    > = LazyLock::new(|| PrecipitationDataset::from_json(RAW_DATA, PRECIPITATION_DATA));
    static CAMPUS_COUNT_DATASET: LazyLock<
        std::result::Result<CampusCountDataset, serde_json::Error>,
    > = LazyLock::new(|| CampusCountDataset::from_json(RAW_DATA, SATELLITE_DATA));
    static AREA_DATASET: LazyLock<std::result::Result<AreaDataset, serde_json::Error>> =
        LazyLock::new(|| AreaDataset::from_json(RAW_DATA, AREA_DATA));
    static COASTLINE_DATASET: LazyLock<
        std::result::Result<CoastlineDistanceDataset, serde_json::Error>,
    > = LazyLock::new(|| CoastlineDistanceDataset::from_json(RAW_DATA, COASTLINE_DATA));
    #[derive(serde::Deserialize)]
    struct RawDataset<'a> {
        #[serde(borrow)]
        universities: Vec<&'a serde_json::value::RawValue>,
    }

    #[derive(serde::Deserialize)]
    struct RawUniversityId {
        id: String,
    }

    fn parse_raw_university_query(
        query: impl IntoIterator<Item = (impl AsRef<str>, impl AsRef<str>)>,
    ) -> std::result::Result<Option<String>, &'static str> {
        let mut university = None;
        for (key, value) in query {
            if key.as_ref() == "university" {
                if university.is_some() {
                    return Err("university must be specified once");
                }
                university = Some(value.as_ref().to_owned());
            }
        }
        Ok(university)
    }

    fn raw_university(id: &str) -> Option<&'static str> {
        let raw_dataset: RawDataset<'_> = serde_json::from_str(RAW_DATA).ok()?;
        raw_dataset.universities.into_iter().find_map(|university| {
            let record: RawUniversityId = serde_json::from_str(university.get()).ok()?;
            (record.id == id).then_some(university.get())
        })
    }

    #[event(fetch)]
    pub async fn main(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
        match route(&req) {
            Ok(response) => Ok(response),
            Err(error) => {
                worker::console_error!("Worker request failed: {error}");
                error_response(500, "Internal server error")
            }
        }
    }

    fn route(req: &Request) -> Result<Response> {
        let url = req.url()?;
        match (url.path(), req.method()) {
            ("/", Method::Get) => Ok(Response::builder()
                .with_status(302)
                .with_header("Location", "/scalar")?
                .empty()),
            ("/scalar", Method::Get) => Ok(Response::builder()
                .with_header("Content-Type", "text/html; charset=utf-8")?
                .fixed(include_bytes!("scalar.html").to_vec())),
            ("/openapi.json", Method::Get) => Ok(Response::builder()
                .with_header("Content-Type", "application/json")?
                .fixed(include_bytes!("openapi.json").to_vec())),
            ("/raw_data.json", Method::Get) => {
                let university = match parse_raw_university_query(url.query_pairs()) {
                    Ok(university) => university,
                    Err(message) => return error_response(400, message),
                };
                let raw_data = match university {
                    Some(id) => match raw_university(&id) {
                        Some(raw_data) => raw_data,
                        None => return error_response(404, "University not found"),
                    },
                    None => RAW_DATA,
                };
                Ok(Response::builder()
                    .with_header("Content-Type", "application/json")?
                    .fixed(raw_data.as_bytes().to_vec()))
            }
            ("/stats", Method::Get) => Response::from_json(dataset()?.stats()),
            ("/precipitation/stats", Method::Get) => {
                Response::from_json(precipitation_dataset()?.stats())
            }
            ("/campus-count/stats", Method::Get) => {
                Response::from_json(campus_count_dataset()?.stats())
            }
            ("/area/stats", Method::Get) => Response::from_json(area_dataset()?.stats()),
            ("/coastline-distance/stats", Method::Get) => {
                Response::from_json(coastline_dataset()?.stats())
            }
            (path @ ("/t-score" | "/image/t-score"), Method::Get) => {
                let query = match parse_ranking_query(url.query_pairs()) {
                    Ok(query) => query,
                    Err(message) => return error_response(400, message),
                };
                let Some(ranking) = query.selection.rows(dataset()?.ranking(None)) else {
                    return error_response(404, "University not found");
                };
                if path == "/t-score" {
                    match query.language {
                        Some(language) => Response::from_json(&LocalizedRanking {
                            rows: ranking,
                            language,
                        }),
                        None => Response::from_json(&ranking),
                    }
                } else {
                    let language = query.language.unwrap_or(Language::Japanese);
                    let content_language = match language {
                        Language::English => "en-US",
                        Language::Japanese => "ja-JP",
                    };
                    let png = chart::render(ranking, language)
                        .map_err(|error| Error::RustError(error.to_string()))?;
                    Ok(Response::builder()
                        .with_header("Content-Type", "image/png")?
                        .with_header("Content-Language", content_language)?
                        .fixed(png))
                }
            }
            (path @ ("/precipitation" | "/image/precipitation"), Method::Get) => {
                let query = match parse_ranking_query(url.query_pairs()) {
                    Ok(query) => query,
                    Err(message) => return error_response(400, message),
                };
                let Some(ranking) = query.selection.rows(precipitation_dataset()?.ranking(None))
                else {
                    return error_response(404, "University not found");
                };
                if path == "/precipitation" {
                    match query.language {
                        Some(language) => Response::from_json(&LocalizedRanking {
                            rows: ranking,
                            language,
                        }),
                        None => Response::from_json(&ranking),
                    }
                } else {
                    let language = query.language.unwrap_or(Language::Japanese);
                    let content_language = match language {
                        Language::English => "en-US",
                        Language::Japanese => "ja-JP",
                    };
                    let png = chart::render_precipitation(ranking, language)
                        .map_err(|error| Error::RustError(error.to_string()))?;
                    Ok(Response::builder()
                        .with_header("Content-Type", "image/png")?
                        .with_header("Content-Language", content_language)?
                        .fixed(png))
                }
            }
            (path @ ("/campus-count" | "/image/campus-count"), Method::Get) => {
                let query = match parse_ranking_query(url.query_pairs()) {
                    Ok(query) => query,
                    Err(message) => return error_response(400, message),
                };
                let Some(ranking) = query.selection.rows(campus_count_dataset()?.ranking(None))
                else {
                    return error_response(404, "University not found");
                };
                if path == "/campus-count" {
                    match query.language {
                        Some(language) => Response::from_json(&LocalizedRanking {
                            rows: ranking,
                            language,
                        }),
                        None => Response::from_json(&ranking),
                    }
                } else {
                    let language = query.language.unwrap_or(Language::Japanese);
                    let content_language = match language {
                        Language::English => "en-US",
                        Language::Japanese => "ja-JP",
                    };
                    let png = chart::render_campus_count(ranking, language)
                        .map_err(|error| Error::RustError(error.to_string()))?;
                    Ok(Response::builder()
                        .with_header("Content-Type", "image/png")?
                        .with_header("Content-Language", content_language)?
                        .fixed(png))
                }
            }
            (path @ ("/area" | "/image/area"), Method::Get) => {
                let query = match parse_ranking_query(url.query_pairs()) {
                    Ok(query) => query,
                    Err(message) => return error_response(400, message),
                };
                let Some(ranking) = query.selection.rows(area_dataset()?.ranking(None)) else {
                    return error_response(404, "University not found");
                };
                if path == "/area" {
                    match query.language {
                        Some(language) => Response::from_json(&LocalizedRanking {
                            rows: ranking,
                            language,
                        }),
                        None => Response::from_json(&ranking),
                    }
                } else {
                    let language = query.language.unwrap_or(Language::Japanese);
                    let content_language = match language {
                        Language::English => "en-US",
                        Language::Japanese => "ja-JP",
                    };
                    let png = chart::render_area(ranking, language)
                        .map_err(|error| Error::RustError(error.to_string()))?;
                    Ok(Response::builder()
                        .with_header("Content-Type", "image/png")?
                        .with_header("Content-Language", content_language)?
                        .fixed(png))
                }
            }
            (path @ ("/coastline-distance" | "/image/coastline-distance"), Method::Get) => {
                let query = match parse_ranking_query(url.query_pairs()) {
                    Ok(query) => query,
                    Err(message) => return error_response(400, message),
                };
                let Some(ranking) = query.selection.rows(coastline_dataset()?.ranking(None)) else {
                    return error_response(404, "University not found");
                };
                if path == "/coastline-distance" {
                    match query.language {
                        Some(language) => Response::from_json(&LocalizedRanking {
                            rows: ranking,
                            language,
                        }),
                        None => Response::from_json(&ranking),
                    }
                } else {
                    let language = query.language.unwrap_or(Language::Japanese);
                    let content_language = match language {
                        Language::English => "en-US",
                        Language::Japanese => "ja-JP",
                    };
                    let png = chart::render_coastline_distance(ranking, language)
                        .map_err(|error| Error::RustError(error.to_string()))?;
                    Ok(Response::builder()
                        .with_header("Content-Type", "image/png")?
                        .with_header("Content-Language", content_language)?
                        .fixed(png))
                }
            }
            (
                "/"
                | "/scalar"
                | "/openapi.json"
                | "/raw_data.json"
                | "/stats"
                | "/t-score"
                | "/image/t-score"
                | "/precipitation"
                | "/image/precipitation"
                | "/precipitation/stats"
                | "/campus-count"
                | "/image/campus-count"
                | "/campus-count/stats"
                | "/area"
                | "/image/area"
                | "/area/stats"
                | "/coastline-distance"
                | "/image/coastline-distance"
                | "/coastline-distance/stats",
                _,
            ) => error_response(405, "Method not allowed"),
            _ => error_response(404, "Not found"),
        }
    }

    fn dataset() -> Result<&'static Dataset> {
        DATASET
            .as_ref()
            .map_err(|error| Error::RustError(error.to_string()))
    }

    fn precipitation_dataset() -> Result<&'static PrecipitationDataset> {
        PRECIPITATION_DATASET
            .as_ref()
            .map_err(|error| Error::RustError(error.to_string()))
    }

    fn campus_count_dataset() -> Result<&'static CampusCountDataset> {
        CAMPUS_COUNT_DATASET
            .as_ref()
            .map_err(|error| Error::RustError(error.to_string()))
    }

    fn area_dataset() -> Result<&'static AreaDataset> {
        AREA_DATASET
            .as_ref()
            .map_err(|error| Error::RustError(error.to_string()))
    }

    fn coastline_dataset() -> Result<&'static CoastlineDistanceDataset> {
        COASTLINE_DATASET
            .as_ref()
            .map_err(|error| Error::RustError(error.to_string()))
    }

    fn error_response(status: u16, message: &'static str) -> Result<Response> {
        #[derive(serde::Serialize)]
        struct ErrorBody {
            error: &'static str,
        }

        let mut response = Response::builder().with_status(status);
        if status == 405 {
            response = response.with_header("Allow", "GET")?;
        }
        response.from_json(&ErrorBody { error: message })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        model::Dataset, parse_ranking_query, Language, LocalizedRanking, RankingSelection,
    };

    const SCIENCE_TOKYO: &str = "science-tokyo";
    const RAW_DATA: &str = include_str!("../national-universities.json");

    #[test]
    fn top_is_optional_and_ignores_other_parameters() {
        let default_query = parse_ranking_query([("other", "1"), ("other", "2")]).unwrap();
        assert_eq!(default_query.selection, RankingSelection::Top(None));
        assert_eq!(default_query.language, None);
        let limited = parse_ranking_query([("other", "bad"), ("top", "002")]).unwrap();
        assert_eq!(limited.selection, RankingSelection::Top(Some(2)));
        assert_eq!(limited.language, None);
    }

    #[test]
    fn top_rejects_duplicates_and_invalid_values() {
        assert!(parse_ranking_query([("top", "2"), ("top", "2")]).is_err());
        for value in ["", "0", "00", "+1", "-1", "1.2", " 1", "1 ", "１"] {
            assert!(
                parse_ranking_query([("top", value)]).is_err(),
                "top={value:?}"
            );
        }
    }

    #[test]
    fn top_caps_large_integers_without_accepting_invalid_suffixes() {
        let large = "9999999999999999999999999999999999999999";
        let query = parse_ranking_query([("top", large)]).unwrap();
        assert_eq!(query.selection, RankingSelection::Top(Some(usize::MAX)));
        assert!(parse_ranking_query([("top", format!("{large}x"))]).is_err());
    }

    #[test]
    fn language_accepts_only_exact_supported_locales_once() {
        for (value, language) in [("ja_JP", Language::Japanese), ("en_US", Language::English)] {
            let query = parse_ranking_query([("language", value)]).unwrap();
            assert_eq!(query.language, Some(language));
        }
        let expected = "language must be a single supported locale (ja_JP or en_US)";
        for value in [
            "", "ja", "ja-JP", "ja_jp", "JA_JP", "ja_JP ", "en-US", "en", "en_us",
        ] {
            assert_eq!(
                parse_ranking_query([("language", value)]).unwrap_err(),
                expected,
                "language={value:?}"
            );
        }
        for values in [
            [("language", "ja_JP"), ("language", "ja_JP")],
            [("language", "en_US"), ("language", "ja_JP")],
        ] {
            assert_eq!(parse_ranking_query(values).unwrap_err(), expected);
        }
    }

    #[test]
    fn university_is_exclusive_with_top_and_cannot_be_repeated() {
        assert!(parse_ranking_query([("university", SCIENCE_TOKYO), ("top", "1")]).is_err());
        assert!(parse_ranking_query([("top", "1"), ("university", SCIENCE_TOKYO)]).is_err());
        let duplicate =
            parse_ranking_query([("university", SCIENCE_TOKYO), ("university", SCIENCE_TOKYO)]);
        assert!(duplicate.is_err());
    }

    #[test]
    fn university_selection_borrows_the_original_nationwide_record() {
        let dataset = Dataset::from_json(RAW_DATA).unwrap();
        let query = parse_ranking_query([("university", SCIENCE_TOKYO)]).unwrap();
        let selected = query.selection.rows(dataset.ranking(None)).unwrap();
        assert_eq!(selected.len(), 1);
        let row = &selected[0];
        assert_eq!(row.university_id, SCIENCE_TOKYO);
        assert!(row.rank > 1);
        assert!(std::ptr::eq(row, &dataset.ranking(None)[row.rank - 1]));

        for id in ["", "institute-of-science-tokyo", "Science-Tokyo"] {
            let query = parse_ranking_query([("university", id)]).unwrap();
            assert!(query.selection.rows(dataset.ranking(None)).is_none());
        }
    }

    #[test]
    fn localized_ranking_adds_only_the_selected_display_name() {
        let dataset = Dataset::from_json(RAW_DATA).unwrap();
        let selection = RankingSelection::University(SCIENCE_TOKYO);
        let rows = selection.rows(dataset.ranking(None)).unwrap();
        let default = serde_json::to_value(rows).unwrap();
        for (language, name) in [
            (Language::English, "Science Tokyo"),
            (Language::Japanese, "東京科学大学"),
        ] {
            let mut localized = serde_json::to_value(LocalizedRanking { rows, language }).unwrap();
            let display_name = localized[0]
                .as_object_mut()
                .unwrap()
                .remove("display_name")
                .unwrap();
            assert_eq!(display_name, name);
            assert_eq!(localized, default);
        }
    }

    #[test]
    fn bundled_precipitation_dataset_matches_and_renders_charts() {
        let precip_raw = include_str!("../precipitation-2026.json");
        let dataset = super::model::PrecipitationDataset::from_json(RAW_DATA, precip_raw).unwrap();
        assert_eq!(dataset.ranking(None).len(), 85);
        assert_eq!(dataset.stats().year, 2026);
        assert_eq!(
            dataset.ranking(None)[0].university_id,
            "university-of-miyazaki"
        );
        for language in [Language::Japanese, Language::English] {
            let png =
                super::chart::render_precipitation(dataset.ranking(Some(5)), language).unwrap();
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        }
    }

    #[test]
    fn bundled_campus_count_dataset_matches_and_renders_charts() {
        let sat_raw = include_str!("../satellite-campuses.json");
        let dataset = super::model::CampusCountDataset::from_json(RAW_DATA, sat_raw).unwrap();
        assert_eq!(dataset.ranking(None).len(), 85);
        assert_eq!(dataset.stats().base_campus_count, 205);
        assert_eq!(dataset.stats().satellite_campus_count, 123);
        assert_eq!(dataset.stats().campus_count, 328);
        assert_eq!(dataset.ranking(None)[0].university_id, "kochi-university");
        for language in [Language::Japanese, Language::English] {
            let png =
                super::chart::render_campus_count(dataset.ranking(Some(5)), language).unwrap();
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        }
    }

    #[test]
    fn bundled_area_dataset_matches_and_renders_charts() {
        let area_raw = include_str!("../land-area-2026.json");
        let dataset = super::model::AreaDataset::from_json(RAW_DATA, area_raw).unwrap();
        assert_eq!(dataset.ranking(None).len(), 85);
        assert_eq!(dataset.stats().year, 2026);
        assert_eq!(
            dataset.ranking(None)[0].university_id,
            "hokkaido-university"
        );
        for language in [Language::Japanese, Language::English] {
            let png = super::chart::render_area(dataset.ranking(Some(5)), language).unwrap();
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        }
    }

    #[test]
    fn bundled_coastline_distance_dataset_matches_and_renders_charts() {
        let distance_raw = include_str!("../coastline-distance.json");
        let dataset =
            super::model::CoastlineDistanceDataset::from_json(RAW_DATA, distance_raw).unwrap();
        assert_eq!(dataset.ranking(None).len(), 85);
        assert_eq!(dataset.ranking(None)[0].university_id, "gunma-university");
        assert_eq!(dataset.ranking(None)[84].university_id, "mie-university");
        for language in [Language::Japanese, Language::English] {
            let png = super::chart::render_coastline_distance(dataset.ranking(Some(5)), language)
                .unwrap();
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        }
    }
}
