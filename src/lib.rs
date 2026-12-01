#[cfg(any(test, target_arch = "wasm32"))]
mod chart;
#[cfg(any(test, target_arch = "wasm32"))]
mod model;

#[cfg(any(test, target_arch = "wasm32"))]
fn parse_top(
    query: impl IntoIterator<Item = (impl AsRef<str>, impl AsRef<str>)>,
) -> Result<Option<usize>, ()> {
    let mut top = None;
    for (key, value) in query {
        if key.as_ref() != "top" {
            continue;
        }
        if top.is_some() {
            return Err(());
        }

        // Any value larger than usize::MAX is already larger than the dataset.
        let count = value.as_ref().bytes().try_fold(0usize, |count, digit| {
            if !digit.is_ascii_digit() {
                return Err(());
            }
            Ok(count
                .saturating_mul(10)
                .saturating_add(usize::from(digit - b'0')))
        })?;
        if count == 0 {
            return Err(());
        }
        top = Some(count);
    }
    Ok(top)
}

#[cfg(target_arch = "wasm32")]
mod cloudflare {
    use std::sync::LazyLock;

    use worker::{event, Context, Env, Error, Method, Request, Response, Result};

    use super::{chart, model::Dataset, parse_top};

    const RAW_DATA: &str = include_str!("../national-universities.json");
    static DATASET: LazyLock<std::result::Result<Dataset, serde_json::Error>> =
        LazyLock::new(|| Dataset::from_json(RAW_DATA));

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
            ("/raw_data.json", Method::Get) => Ok(Response::builder()
                .with_header("Content-Type", "application/json")?
                .fixed(RAW_DATA.as_bytes().to_vec())),
            ("/stats", Method::Get) => Response::from_json(dataset()?.stats()),
            (path @ ("/t-score" | "/image/t-score"), Method::Get) => {
                let Ok(top) = parse_top(url.query_pairs()) else {
                    return error_response(400, "top must be a single positive integer");
                };
                let ranking = dataset()?.ranking(top);
                if path == "/t-score" {
                    Response::from_json(&ranking)
                } else {
                    let png = chart::render(ranking)
                        .map_err(|error| Error::RustError(error.to_string()))?;
                    Ok(Response::builder()
                        .with_header("Content-Type", "image/png")?
                        .fixed(png))
                }
            }
            ("/raw_data.json" | "/stats" | "/t-score" | "/image/t-score", _) => {
                error_response(405, "Method not allowed")
            }
            _ => error_response(404, "Not found"),
        }
    }

    fn dataset() -> Result<&'static Dataset> {
        DATASET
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
    use super::parse_top;

    #[test]
    fn top_is_optional_and_ignores_other_parameters() {
        assert_eq!(parse_top([("other", "1"), ("other", "2")]), Ok(None));
        assert_eq!(parse_top([("other", "bad"), ("top", "002")]), Ok(Some(2)));
    }

    #[test]
    fn top_rejects_duplicates_and_invalid_values() {
        assert_eq!(parse_top([("top", "2"), ("top", "2")]), Err(()));
        for value in ["", "0", "00", "+1", "-1", "1.2", " 1", "1 ", "１"] {
            assert_eq!(parse_top([("top", value)]), Err(()), "top={value:?}");
        }
    }

    #[test]
    fn top_caps_large_integers_without_accepting_invalid_suffixes() {
        let large = "9999999999999999999999999999999999999999";
        assert_eq!(parse_top([("top", large)]), Ok(Some(usize::MAX)));
        assert_eq!(parse_top([("top", format!("{large}x"))]), Err(()));
    }
}
