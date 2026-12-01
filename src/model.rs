use std::{borrow::Cow, collections::HashSet};

use serde::{de::Error as _, Deserialize, Serialize};
use serde_json::Error;

pub struct Dataset {
    ranked: Vec<RankedUniversity>,
    stats: Stats,
}

#[derive(Clone, Serialize)]
pub struct RankedUniversity {
    pub rank: usize,
    pub university_id: String,
    pub name: Name,
    pub headquarters_campus_id: String,
    pub location: Location,
    pub coordinates: Coordinates,
    pub elevation_m: f64,
    pub t_score: f64,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Name {
    pub ja: String,
    pub en: String,
}

#[derive(Clone, Serialize)]
pub struct Location {
    pub prefecture: String,
    pub city: String,
    pub address: String,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Serialize)]
pub struct Stats {
    pub schema_version: String,
    pub university_count: usize,
    pub campus_count: usize,
    pub headquarters_count: usize,
    pub mean_elevation_m: f64,
    pub population_stddev_m: f64,
    pub highest: RankedUniversity,
    pub lowest: RankedUniversity,
}

#[derive(Deserialize)]
struct SourceDataset<'a> {
    schema_version: String,
    #[serde(borrow)]
    universities: Vec<SourceUniversity<'a>>,
}

#[derive(Deserialize)]
struct SourceUniversity<'a> {
    id: String,
    name: Name,
    headquarters_campus_id: String,
    #[serde(borrow)]
    campuses: Vec<SourceCampus<'a>>,
}

#[derive(Deserialize)]
struct SourceCampus<'a> {
    #[serde(borrow)]
    id: Cow<'a, str>,
    #[serde(borrow)]
    location: Option<SourceLocation<'a>>,
    coordinates: Option<Coordinates>,
    elevation_m: Option<f64>,
}

#[derive(Deserialize)]
struct SourceLocation<'a> {
    #[serde(borrow)]
    prefecture: Cow<'a, str>,
    #[serde(borrow)]
    city: Cow<'a, str>,
    #[serde(borrow)]
    address: Cow<'a, str>,
}

impl SourceUniversity<'_> {
    fn into_ranked(self) -> Result<RankedUniversity, Error> {
        let campus = {
            let mut matches = self
                .campuses
                .into_iter()
                .filter(|campus| campus.id == self.headquarters_campus_id.as_str());
            let campus = matches.next().ok_or_else(|| {
                Error::custom(format!(
                    "university {} has no headquarters campus {}",
                    self.id, self.headquarters_campus_id
                ))
            })?;
            if matches.next().is_some() {
                return Err(Error::custom(format!(
                    "university {} has multiple headquarters campuses with id {}",
                    self.id, self.headquarters_campus_id
                )));
            }
            campus
        };
        let missing = |field| {
            Error::custom(format!(
                "headquarters campus {} of university {} is missing {}",
                self.headquarters_campus_id, self.id, field
            ))
        };
        let location = campus.location.ok_or_else(|| missing("location"))?;
        let coordinates = campus.coordinates.ok_or_else(|| missing("coordinates"))?;
        let elevation_m = campus.elevation_m.ok_or_else(|| missing("elevation_m"))?;
        if !elevation_m.is_finite() {
            return Err(Error::custom(format!(
                "headquarters elevation of university {} must be finite",
                self.id
            )));
        }
        Ok(RankedUniversity {
            rank: 0,
            university_id: self.id,
            name: self.name,
            headquarters_campus_id: self.headquarters_campus_id,
            location: Location {
                prefecture: location.prefecture.into_owned(),
                city: location.city.into_owned(),
                address: location.address.into_owned(),
            },
            coordinates,
            elevation_m,
            t_score: 50.0,
        })
    }
}

impl Dataset {
    pub fn from_json(json: &'static str) -> Result<Self, Error> {
        let source: SourceDataset<'_> = serde_json::from_str(json)?;
        let university_count = source.universities.len();
        if university_count == 0 {
            return Err(Error::custom("dataset contains no universities"));
        }
        {
            let mut ids = HashSet::with_capacity(university_count);
            for university in &source.universities {
                if !ids.insert(university.id.as_str()) {
                    return Err(Error::custom(format!(
                        "duplicate university id {}",
                        university.id
                    )));
                }
            }
        }

        let mut ranked = Vec::with_capacity(university_count);
        let mut campus_count = 0;
        for university in source.universities {
            campus_count += university.campuses.len();
            ranked.push(university.into_ranked()?);
        }
        ranked.sort_unstable_by(|a, b| {
            b.elevation_m
                .partial_cmp(&a.elevation_m)
                .expect("headquarters elevations are finite")
                .then_with(|| a.university_id.cmp(&b.university_id))
        });

        let highest = ranked[0].elevation_m;
        let lowest = ranked[university_count - 1].elevation_m;
        let (mean_elevation_m, population_stddev_m) = if highest == lowest {
            (highest, 0.0)
        } else {
            let count = university_count as f64;
            let mean = ranked.iter().map(|record| record.elevation_m).sum::<f64>() / count;
            let variance = ranked
                .iter()
                .map(|record| {
                    let delta = record.elevation_m - mean;
                    delta * delta
                })
                .sum::<f64>()
                / count;
            if !mean.is_finite() || !variance.is_finite() {
                return Err(Error::custom(
                    "headquarters elevation statistics must be finite",
                ));
            }
            (mean, variance.sqrt())
        };

        for (index, record) in ranked.iter_mut().enumerate() {
            record.rank = index + 1;
            if population_stddev_m != 0.0 {
                record.t_score =
                    50.0 + 10.0 * ((record.elevation_m - mean_elevation_m) / population_stddev_m);
                if !record.t_score.is_finite() {
                    return Err(Error::custom(format!(
                        "T-score of university {} must be finite",
                        record.university_id
                    )));
                }
            }
        }

        let stats = Stats {
            schema_version: source.schema_version,
            university_count,
            campus_count,
            headquarters_count: university_count,
            mean_elevation_m,
            population_stddev_m,
            highest: ranked[0].clone(),
            lowest: ranked[university_count - 1].clone(),
        };
        Ok(Self { ranked, stats })
    }

    pub fn ranking(&self, top: Option<usize>) -> &[RankedUniversity] {
        &self.ranked[..top.unwrap_or(self.ranked.len()).min(self.ranked.len())]
    }

    pub fn stats(&self) -> &Stats {
        &self.stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = r#"{
        "schema_version": "1.0.0",
        "universities": [
            {"id": "b", "name": {"ja": "B大学", "en": "B University"},
             "headquarters_campus_id": "main", "campuses": [
                {"id": "other", "elevation_m": 900},
                {"id": "main", "elevation_m": 10,
                 "location": {"prefecture": "P", "city": "C", "address": "2 Main St"},
                 "coordinates": {"latitude": 37, "longitude": 140}}
            ]},
            {"id": "z", "name": {"ja": "Z大学", "en": "Z University"},
             "headquarters_campus_id": "hq", "campuses": [
                {"id": "hq", "elevation_m": 40,
                 "location": {"prefecture": "P", "city": "C", "address": "3 Main St"},
                 "coordinates": {"latitude": 38, "longitude": 141}}
            ]},
            {"id": "a", "name": {"ja": "A大学", "en": "A University"},
             "headquarters_campus_id": "main", "campuses": [
                {"id": "main", "elevation_m": 10,
                 "location": {"prefecture": "P", "city": "C", "address": "1 Main St"},
                 "coordinates": {"latitude": 36, "longitude": 139}}
            ]}
        ]
    }"#;

    #[test]
    fn ranks_headquarters_only_with_ordinal_id_tiebreaks() {
        let dataset = Dataset::from_json(DATA).unwrap();
        let ranked = dataset.ranking(None);
        assert_eq!(
            ranked
                .iter()
                .map(|record| (record.rank, record.university_id.as_str()))
                .collect::<Vec<_>>(),
            [(1, "z"), (2, "a"), (3, "b")]
        );
        let headquarters = &ranked[2];
        assert_eq!(headquarters.elevation_m, 10.0);
        let json = serde_json::to_value(headquarters).unwrap();
        assert_eq!(json["headquarters_campus_id"], "main");
        assert_eq!(json["location"]["address"], "2 Main St");
        assert_eq!(json["coordinates"]["latitude"], 37.0);
        assert_eq!(ranked[1].t_score, headquarters.t_score);

        let stats = dataset.stats();
        assert_eq!(stats.schema_version, "1.0.0");
        assert_eq!(stats.university_count, 3);
        assert_eq!(stats.campus_count, 4);
        assert_eq!(stats.headquarters_count, 3);
        assert_eq!(stats.mean_elevation_m, 20.0);
        let expected_stddev = 200.0_f64.sqrt();
        assert_eq!(stats.population_stddev_m, expected_stddev);
        assert!((ranked[0].t_score - (50.0 + 200.0 / expected_stddev)).abs() < 1e-12);
        assert_eq!(stats.highest.university_id, "z");
        assert_eq!(stats.lowest.university_id, "b");
    }

    #[test]
    fn equal_elevations_have_zero_deviation_and_t_scores_of_fifty() {
        let dataset = Dataset::from_json(
            r#"{
                "schema_version": "1.0.0",
                "universities": [
                    {"id": "c", "name": {"ja": "C", "en": "C"},
                     "headquarters_campus_id": "hq", "campuses": [
                        {"id": "hq", "elevation_m": 0.1,
                         "location": {"prefecture": "P", "city": "C", "address": "A"},
                         "coordinates": {"latitude": 36, "longitude": 139}}
                    ]},
                    {"id": "b", "name": {"ja": "B", "en": "B"},
                     "headquarters_campus_id": "hq", "campuses": [
                        {"id": "hq", "elevation_m": 0.1,
                         "location": {"prefecture": "P", "city": "C", "address": "A"},
                         "coordinates": {"latitude": 36, "longitude": 139}}
                    ]},
                    {"id": "a", "name": {"ja": "A", "en": "A"},
                     "headquarters_campus_id": "hq", "campuses": [
                        {"id": "hq", "elevation_m": 0.1,
                         "location": {"prefecture": "P", "city": "C", "address": "A"},
                         "coordinates": {"latitude": 36, "longitude": 139}}
                    ]}
                ]
            }"#,
        )
        .unwrap();
        assert_eq!(dataset.stats().mean_elevation_m, 0.1);
        assert_eq!(dataset.stats().population_stddev_m, 0.0);
        assert_eq!(
            dataset
                .ranking(None)
                .iter()
                .map(|record| (record.rank, record.university_id.as_str(), record.t_score))
                .collect::<Vec<_>>(),
            [(1, "a", 50.0), (2, "b", 50.0), (3, "c", 50.0)]
        );
    }

    #[test]
    fn top_limits_the_same_ranked_slice() {
        let dataset = Dataset::from_json(DATA).unwrap();
        let ranked = dataset.ranking(None);
        let top = dataset.ranking(Some(2));
        assert_eq!(top.len(), 2);
        assert!(std::ptr::eq(&top[0], &ranked[0]));
        assert_eq!(top[1].rank, 2);
        assert!(dataset.ranking(Some(0)).is_empty());
        assert_eq!(dataset.ranking(Some(usize::MAX)).len(), ranked.len());
    }
}
