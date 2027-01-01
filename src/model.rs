use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
};

use serde::{de::Error as _, Deserialize, Serialize};
use serde_json::Error;

pub struct Dataset {
    ranked: Vec<RankedUniversity>,
    stats: Stats,
}

pub struct PrecipitationDataset {
    ranked: Vec<PrecipitationRankedUniversity>,
    stats: PrecipitationStats,
}

pub struct CampusCountDataset {
    ranked: Vec<CampusCountRankedUniversity>,
    stats: CampusCountStats,
}

pub struct AreaDataset {
    ranked: Vec<AreaRankedUniversity>,
    stats: AreaStats,
}

pub struct CoastlineDistanceDataset {
    ranked: Vec<CoastlineDistanceRankedUniversity>,
    stats: CoastlineDistanceStats,
}

#[derive(Clone, Serialize)]
pub struct CoastlineDistanceRankedUniversity {
    pub rank: usize,
    pub university_id: String,
    pub name: Name,
    pub headquarters_campus_id: String,
    pub location: Location,
    pub coordinates: Coordinates,
    pub coastline_distance_km: f64,
    pub t_score: f64,
}

#[derive(Clone, Serialize)]
pub struct AreaRankedUniversity {
    pub rank: usize,
    pub university_id: String,
    pub name: Name,
    pub headquarters_campus_id: String,
    pub location: Location,
    pub coordinates: Coordinates,
    pub area_m2: u64,
    pub data_year: u16,
    pub t_score: f64,
}

#[derive(Clone, Serialize)]
pub struct CampusCountRankedUniversity {
    pub rank: usize,
    pub university_id: String,
    pub name: Name,
    pub headquarters_campus_id: String,
    pub location: Location,
    pub coordinates: Coordinates,
    pub campus_count: usize,
    pub base_campus_count: usize,
    pub satellite_campus_count: usize,
    pub t_score: f64,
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

#[derive(Clone, Serialize)]
pub struct PrecipitationRankedUniversity {
    pub rank: usize,
    pub university_id: String,
    pub name: Name,
    pub headquarters_campus_id: String,
    pub location: Location,
    pub coordinates: Coordinates,
    pub precipitation_mm: f64,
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

#[derive(Serialize)]
pub struct PrecipitationStats {
    pub schema_version: String,
    pub year: u16,
    pub university_count: usize,
    pub campus_count: usize,
    pub headquarters_count: usize,
    pub mean_precipitation_mm: f64,
    pub population_stddev_mm: f64,
    pub highest: PrecipitationRankedUniversity,
    pub lowest: PrecipitationRankedUniversity,
}

#[derive(Serialize)]
pub struct CampusCountStats {
    pub schema_version: String,
    pub university_count: usize,
    pub campus_count: usize,
    pub base_campus_count: usize,
    pub satellite_campus_count: usize,
    pub headquarters_count: usize,
    pub mean_campus_count: f64,
    pub population_stddev_campuses: f64,
    pub highest: CampusCountRankedUniversity,
    pub lowest: CampusCountRankedUniversity,
}

#[derive(Deserialize)]
struct SourceSatelliteDataset {
    universities: Vec<SourceSatelliteRecord>,
}

#[derive(Deserialize)]
struct SourceSatelliteRecord {
    university_id: String,
    satellites: Vec<serde_json::Value>,
}

#[derive(Serialize)]
pub struct AreaStats {
    pub schema_version: String,
    pub year: u16,
    pub university_count: usize,
    pub campus_count: usize,
    pub headquarters_count: usize,
    pub mean_area_m2: f64,
    pub population_stddev_m2: f64,
    pub highest: AreaRankedUniversity,
    pub lowest: AreaRankedUniversity,
}

#[derive(Serialize)]
pub struct CoastlineDistanceStats {
    pub schema_version: String,
    pub university_count: usize,
    pub campus_count: usize,
    pub headquarters_count: usize,
    pub mean_coastline_distance_km: f64,
    pub population_stddev_km: f64,
    pub farthest: CoastlineDistanceRankedUniversity,
    pub closest: CoastlineDistanceRankedUniversity,
}

#[derive(Deserialize)]
struct SourceCoastlineDistanceDataset {
    schema_version: String,
    universities: Vec<SourceCoastlineDistanceRecord>,
}

#[derive(Deserialize)]
struct SourceCoastlineDistanceRecord {
    university_id: String,
    headquarters_campus_id: String,
    coastline_distance_km: f64,
}

#[derive(Deserialize)]
struct SourceAreaDataset {
    schema_version: String,
    year: u16,
    universities: Vec<SourceAreaRecord>,
}

#[derive(Deserialize)]
struct SourceAreaRecord {
    university_id: String,
    area_m2: u64,
    data_year: u16,
}

#[derive(Deserialize)]
struct SourcePrecipitationDataset {
    schema_version: String,
    year: u16,
    universities: Vec<SourcePrecipitationRecord>,
}

#[derive(Deserialize)]
struct SourcePrecipitationRecord {
    university_id: String,
    headquarters_campus_id: String,
    precipitation_mm: f64,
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

fn mean_and_population_stddev(values: &[f64], label: &str) -> Result<(f64, f64), Error> {
    let first = values[0];
    let last = values[values.len() - 1];
    if first == last {
        return Ok((first, 0.0));
    }
    let count = values.len() as f64;
    let mean = values.iter().sum::<f64>() / count;
    let variance = values
        .iter()
        .map(|&value| {
            let delta = value - mean;
            delta * delta
        })
        .sum::<f64>()
        / count;
    if !mean.is_finite() || !variance.is_finite() {
        return Err(Error::custom(format!(
            "headquarters {label} statistics must be finite"
        )));
    }
    Ok((mean, variance.sqrt()))
}

impl PrecipitationDataset {
    pub fn from_json(
        base_json: &'static str,
        precipitation_json: &'static str,
    ) -> Result<Self, Error> {
        let source: SourceDataset<'_> = serde_json::from_str(base_json)?;
        let precip: SourcePrecipitationDataset = serde_json::from_str(precipitation_json)?;
        let university_count = source.universities.len();
        if university_count == 0 {
            return Err(Error::custom("dataset contains no universities"));
        }

        let mut precip_by_id = HashMap::with_capacity(precip.universities.len());
        for record in precip.universities {
            if !record.precipitation_mm.is_finite() || record.precipitation_mm < 0.0 {
                return Err(Error::custom(format!(
                    "precipitation of university {} must be finite and non-negative",
                    record.university_id
                )));
            }
            let university_id = record.university_id.clone();
            if precip_by_id.insert(university_id.clone(), record).is_some() {
                return Err(Error::custom(format!(
                    "duplicate precipitation university id {university_id}"
                )));
            }
        }

        let mut ids = HashSet::with_capacity(university_count);
        let mut ranked = Vec::with_capacity(university_count);
        let mut campus_count = 0;
        for university in source.universities {
            if !ids.insert(university.id.clone()) {
                return Err(Error::custom(format!(
                    "duplicate university id {}",
                    university.id
                )));
            }
            campus_count += university.campuses.len();
            let base = university.into_ranked()?;
            let record = precip_by_id.remove(&base.university_id).ok_or_else(|| {
                Error::custom(format!(
                    "missing precipitation record for university {}",
                    base.university_id
                ))
            })?;
            if record.headquarters_campus_id != base.headquarters_campus_id {
                return Err(Error::custom(format!(
                    "headquarters campus mismatch for university {}: expected {}, got {}",
                    base.university_id, base.headquarters_campus_id, record.headquarters_campus_id
                )));
            }
            ranked.push(PrecipitationRankedUniversity {
                rank: 0,
                university_id: base.university_id,
                name: base.name,
                headquarters_campus_id: base.headquarters_campus_id,
                location: base.location,
                coordinates: base.coordinates,
                precipitation_mm: record.precipitation_mm,
                t_score: 50.0,
            });
        }
        if !precip_by_id.is_empty() {
            return Err(Error::custom(
                "precipitation dataset contains unknown university ids",
            ));
        }

        ranked.sort_unstable_by(|a, b| {
            b.precipitation_mm
                .partial_cmp(&a.precipitation_mm)
                .expect("headquarters precipitation values are finite")
                .then_with(|| a.university_id.cmp(&b.university_id))
        });

        let values: Vec<f64> = ranked
            .iter()
            .map(|record| record.precipitation_mm)
            .collect();
        let (mean_precipitation_mm, population_stddev_mm) =
            mean_and_population_stddev(&values, "precipitation")?;

        for (index, record) in ranked.iter_mut().enumerate() {
            record.rank = index + 1;
            if population_stddev_mm != 0.0 {
                record.t_score = 50.0
                    + 10.0
                        * ((record.precipitation_mm - mean_precipitation_mm)
                            / population_stddev_mm);
                if !record.t_score.is_finite() {
                    return Err(Error::custom(format!(
                        "precipitation T-score of university {} must be finite",
                        record.university_id
                    )));
                }
            }
        }

        let stats = PrecipitationStats {
            schema_version: precip.schema_version,
            year: precip.year,
            university_count,
            campus_count,
            headquarters_count: university_count,
            mean_precipitation_mm,
            population_stddev_mm,
            highest: ranked[0].clone(),
            lowest: ranked[university_count - 1].clone(),
        };
        Ok(Self { ranked, stats })
    }

    pub fn ranking(&self, top: Option<usize>) -> &[PrecipitationRankedUniversity] {
        &self.ranked[..top.unwrap_or(self.ranked.len()).min(self.ranked.len())]
    }

    pub fn stats(&self) -> &PrecipitationStats {
        &self.stats
    }
}

impl CampusCountDataset {
    pub fn from_json(json: &'static str, satellites_json: &'static str) -> Result<Self, Error> {
        let source: SourceDataset<'_> = serde_json::from_str(json)?;
        let satellites: SourceSatelliteDataset = serde_json::from_str(satellites_json)?;
        let university_count = source.universities.len();
        if university_count == 0 {
            return Err(Error::custom("dataset contains no universities"));
        }

        let mut sat_by_id = HashMap::with_capacity(satellites.universities.len());
        for record in satellites.universities {
            let university_id = record.university_id;
            if sat_by_id
                .insert(university_id.clone(), record.satellites.len())
                .is_some()
            {
                return Err(Error::custom(format!(
                    "duplicate satellite university id {university_id}"
                )));
            }
        }

        let mut ids = HashSet::with_capacity(university_count);
        let mut ranked = Vec::with_capacity(university_count);
        let mut total_base_count = 0;
        let mut total_satellite_count = 0;
        for university in source.universities {
            if !ids.insert(university.id.clone()) {
                return Err(Error::custom(format!(
                    "duplicate university id {}",
                    university.id
                )));
            }
            let base_count = university.campuses.len();
            let base = university.into_ranked()?;
            let satellite_count = sat_by_id.remove(&base.university_id).ok_or_else(|| {
                Error::custom(format!(
                    "missing satellite record for university {}",
                    base.university_id
                ))
            })?;
            total_base_count += base_count;
            total_satellite_count += satellite_count;
            ranked.push(CampusCountRankedUniversity {
                rank: 0,
                university_id: base.university_id,
                name: base.name,
                headquarters_campus_id: base.headquarters_campus_id,
                location: base.location,
                coordinates: base.coordinates,
                campus_count: base_count + satellite_count,
                base_campus_count: base_count,
                satellite_campus_count: satellite_count,
                t_score: 50.0,
            });
        }
        if !sat_by_id.is_empty() {
            return Err(Error::custom(
                "satellite dataset contains unknown university ids",
            ));
        }

        ranked.sort_unstable_by(|a, b| {
            b.campus_count
                .cmp(&a.campus_count)
                .then_with(|| a.university_id.cmp(&b.university_id))
        });

        let values: Vec<f64> = ranked
            .iter()
            .map(|record| record.campus_count as f64)
            .collect();
        let (mean_campus_count, population_stddev_campuses) =
            mean_and_population_stddev(&values, "campus count")?;

        for (index, record) in ranked.iter_mut().enumerate() {
            record.rank = index + 1;
            if population_stddev_campuses != 0.0 {
                record.t_score = 50.0
                    + 10.0
                        * ((record.campus_count as f64 - mean_campus_count)
                            / population_stddev_campuses);
                if !record.t_score.is_finite() {
                    return Err(Error::custom(format!(
                        "campus count T-score of university {} must be finite",
                        record.university_id
                    )));
                }
            }
        }

        let stats = CampusCountStats {
            schema_version: source.schema_version,
            university_count,
            campus_count: total_base_count + total_satellite_count,
            base_campus_count: total_base_count,
            satellite_campus_count: total_satellite_count,
            headquarters_count: university_count,
            mean_campus_count,
            population_stddev_campuses,
            highest: ranked[0].clone(),
            lowest: ranked[university_count - 1].clone(),
        };
        Ok(Self { ranked, stats })
    }

    pub fn ranking(&self, top: Option<usize>) -> &[CampusCountRankedUniversity] {
        &self.ranked[..top.unwrap_or(self.ranked.len()).min(self.ranked.len())]
    }

    pub fn stats(&self) -> &CampusCountStats {
        &self.stats
    }
}

impl AreaDataset {
    pub fn from_json(base_json: &'static str, area_json: &'static str) -> Result<Self, Error> {
        let source: SourceDataset<'_> = serde_json::from_str(base_json)?;
        let area: SourceAreaDataset = serde_json::from_str(area_json)?;
        let university_count = source.universities.len();
        if university_count == 0 {
            return Err(Error::custom("dataset contains no universities"));
        }

        let mut area_by_id = HashMap::with_capacity(area.universities.len());
        for record in area.universities {
            let university_id = record.university_id.clone();
            if area_by_id.insert(university_id.clone(), record).is_some() {
                return Err(Error::custom(format!(
                    "duplicate area university id {university_id}"
                )));
            }
        }

        let mut ids = HashSet::with_capacity(university_count);
        let mut ranked = Vec::with_capacity(university_count);
        let mut campus_count = 0;
        for university in source.universities {
            if !ids.insert(university.id.clone()) {
                return Err(Error::custom(format!(
                    "duplicate university id {}",
                    university.id
                )));
            }
            campus_count += university.campuses.len();
            let base = university.into_ranked()?;
            let record = area_by_id.remove(&base.university_id).ok_or_else(|| {
                Error::custom(format!(
                    "missing area record for university {}",
                    base.university_id
                ))
            })?;
            ranked.push(AreaRankedUniversity {
                rank: 0,
                university_id: base.university_id,
                name: base.name,
                headquarters_campus_id: base.headquarters_campus_id,
                location: base.location,
                coordinates: base.coordinates,
                area_m2: record.area_m2,
                data_year: record.data_year,
                t_score: 50.0,
            });
        }
        if !area_by_id.is_empty() {
            return Err(Error::custom(
                "area dataset contains unknown university ids",
            ));
        }

        ranked.sort_unstable_by(|a, b| {
            b.area_m2
                .cmp(&a.area_m2)
                .then_with(|| a.university_id.cmp(&b.university_id))
        });

        let values: Vec<f64> = ranked.iter().map(|record| record.area_m2 as f64).collect();
        let (mean_area_m2, population_stddev_m2) = mean_and_population_stddev(&values, "area")?;

        for (index, record) in ranked.iter_mut().enumerate() {
            record.rank = index + 1;
            if population_stddev_m2 != 0.0 {
                record.t_score =
                    50.0 + 10.0 * ((record.area_m2 as f64 - mean_area_m2) / population_stddev_m2);
                if !record.t_score.is_finite() {
                    return Err(Error::custom(format!(
                        "area T-score of university {} must be finite",
                        record.university_id
                    )));
                }
            }
        }

        let stats = AreaStats {
            schema_version: area.schema_version,
            year: area.year,
            university_count,
            campus_count,
            headquarters_count: university_count,
            mean_area_m2,
            population_stddev_m2,
            highest: ranked[0].clone(),
            lowest: ranked[university_count - 1].clone(),
        };
        Ok(Self { ranked, stats })
    }

    pub fn ranking(&self, top: Option<usize>) -> &[AreaRankedUniversity] {
        &self.ranked[..top.unwrap_or(self.ranked.len()).min(self.ranked.len())]
    }

    pub fn stats(&self) -> &AreaStats {
        &self.stats
    }
}

impl CoastlineDistanceDataset {
    pub fn from_json(base_json: &'static str, distance_json: &'static str) -> Result<Self, Error> {
        let source: SourceDataset<'_> = serde_json::from_str(base_json)?;
        let distance: SourceCoastlineDistanceDataset = serde_json::from_str(distance_json)?;
        let university_count = source.universities.len();
        if university_count == 0 {
            return Err(Error::custom("dataset contains no universities"));
        }

        let mut distance_by_id = HashMap::with_capacity(distance.universities.len());
        for record in distance.universities {
            if !record.coastline_distance_km.is_finite() || record.coastline_distance_km < 0.0 {
                return Err(Error::custom(format!(
                    "coastline distance of university {} must be finite and non-negative",
                    record.university_id
                )));
            }
            let university_id = record.university_id.clone();
            if distance_by_id
                .insert(university_id.clone(), record)
                .is_some()
            {
                return Err(Error::custom(format!(
                    "duplicate coastline distance university id {university_id}"
                )));
            }
        }

        let mut ids = HashSet::with_capacity(university_count);
        let mut ranked = Vec::with_capacity(university_count);
        let mut campus_count = 0;
        for university in source.universities {
            if !ids.insert(university.id.clone()) {
                return Err(Error::custom(format!(
                    "duplicate university id {}",
                    university.id
                )));
            }
            campus_count += university.campuses.len();
            let base = university.into_ranked()?;
            let record = distance_by_id.remove(&base.university_id).ok_or_else(|| {
                Error::custom(format!(
                    "missing coastline distance record for university {}",
                    base.university_id
                ))
            })?;
            if record.headquarters_campus_id != base.headquarters_campus_id {
                return Err(Error::custom(format!(
                    "headquarters campus mismatch for university {}: expected {}, got {}",
                    base.university_id, base.headquarters_campus_id, record.headquarters_campus_id
                )));
            }
            ranked.push(CoastlineDistanceRankedUniversity {
                rank: 0,
                university_id: base.university_id,
                name: base.name,
                headquarters_campus_id: base.headquarters_campus_id,
                location: base.location,
                coordinates: base.coordinates,
                coastline_distance_km: record.coastline_distance_km,
                t_score: 50.0,
            });
        }
        if !distance_by_id.is_empty() {
            return Err(Error::custom(
                "coastline distance dataset contains unknown university ids",
            ));
        }

        ranked.sort_unstable_by(|a, b| {
            b.coastline_distance_km
                .partial_cmp(&a.coastline_distance_km)
                .expect("headquarters coastline distances are finite")
                .then_with(|| a.university_id.cmp(&b.university_id))
        });

        let values: Vec<f64> = ranked
            .iter()
            .map(|record| record.coastline_distance_km)
            .collect();
        let (mean_coastline_distance_km, population_stddev_km) =
            mean_and_population_stddev(&values, "coastline distance")?;

        for (index, record) in ranked.iter_mut().enumerate() {
            record.rank = index + 1;
            if population_stddev_km != 0.0 {
                record.t_score = 50.0
                    + 10.0
                        * ((record.coastline_distance_km - mean_coastline_distance_km)
                            / population_stddev_km);
                if !record.t_score.is_finite() {
                    return Err(Error::custom(format!(
                        "coastline distance T-score of university {} must be finite",
                        record.university_id
                    )));
                }
            }
        }

        let stats = CoastlineDistanceStats {
            schema_version: distance.schema_version,
            university_count,
            campus_count,
            headquarters_count: university_count,
            mean_coastline_distance_km,
            population_stddev_km,
            farthest: ranked[0].clone(),
            closest: ranked[university_count - 1].clone(),
        };
        Ok(Self { ranked, stats })
    }

    pub fn ranking(&self, top: Option<usize>) -> &[CoastlineDistanceRankedUniversity] {
        &self.ranked[..top.unwrap_or(self.ranked.len()).min(self.ranked.len())]
    }

    pub fn stats(&self) -> &CoastlineDistanceStats {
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

    #[test]
    fn precipitation_ranks_descending_with_id_tiebreaks_and_stats() {
        let precip = r#"{
            "schema_version": "1.0.0",
            "year": 2026,
            "universities": [
                {"university_id": "b", "headquarters_campus_id": "main", "precipitation_mm": 1200.0},
                {"university_id": "z", "headquarters_campus_id": "hq", "precipitation_mm": 1800.0},
                {"university_id": "a", "headquarters_campus_id": "main", "precipitation_mm": 1200.0}
            ]
        }"#;
        let dataset = PrecipitationDataset::from_json(DATA, precip).unwrap();
        let ranked = dataset.ranking(None);
        assert_eq!(
            ranked
                .iter()
                .map(|record| (record.rank, record.university_id.as_str()))
                .collect::<Vec<_>>(),
            [(1, "z"), (2, "a"), (3, "b")]
        );
        assert_eq!(ranked[0].precipitation_mm, 1800.0);
        assert_eq!(ranked[1].t_score, ranked[2].t_score);
        let stats = dataset.stats();
        assert_eq!(stats.year, 2026);
        assert_eq!(stats.university_count, 3);
        assert_eq!(stats.mean_precipitation_mm, 1400.0);
        let expected_stddev = (240000.0_f64 / 3.0).sqrt();
        assert!((stats.population_stddev_mm - expected_stddev).abs() < 1e-12);
        assert_eq!(stats.highest.university_id, "z");
        assert_eq!(stats.lowest.university_id, "b");
    }

    #[test]
    fn campus_count_ranks_descending_with_id_tiebreaks_and_stats() {
        let satellites = r#"{
            "universities": [
                {"university_id": "b", "satellites": []},
                {"university_id": "z", "satellites": [{}, {}]},
                {"university_id": "a", "satellites": [{}]}
            ]
        }"#;
        let dataset = CampusCountDataset::from_json(DATA, satellites).unwrap();
        let ranked = dataset.ranking(None);
        assert_eq!(
            ranked
                .iter()
                .map(|record| (
                    record.rank,
                    record.university_id.as_str(),
                    record.campus_count,
                    record.base_campus_count,
                    record.satellite_campus_count
                ))
                .collect::<Vec<_>>(),
            [(1, "z", 3, 1, 2), (2, "a", 2, 1, 1), (3, "b", 2, 2, 0)]
        );
        assert_eq!(ranked[1].t_score, ranked[2].t_score);
        let stats = dataset.stats();
        assert_eq!(stats.university_count, 3);
        assert_eq!(stats.campus_count, 7);
        assert_eq!(stats.base_campus_count, 4);
        assert_eq!(stats.satellite_campus_count, 3);
        assert_eq!(stats.highest.university_id, "z");
        assert_eq!(stats.lowest.university_id, "b");
    }

    #[test]
    fn area_ranks_descending_with_id_tiebreaks_and_stats() {
        let area = r#"{
            "schema_version": "1.0.0",
            "year": 2026,
            "universities": [
                {"university_id": "b", "area_m2": 1000, "data_year": 2026},
                {"university_id": "z", "area_m2": 3000, "data_year": 2025},
                {"university_id": "a", "area_m2": 1000, "data_year": 2026}
            ]
        }"#;
        let dataset = AreaDataset::from_json(DATA, area).unwrap();
        let ranked = dataset.ranking(None);
        assert_eq!(
            ranked
                .iter()
                .map(|record| (record.rank, record.university_id.as_str(), record.area_m2))
                .collect::<Vec<_>>(),
            [(1, "z", 3000), (2, "a", 1000), (3, "b", 1000)]
        );
        assert_eq!(ranked[0].data_year, 2025);
        assert_eq!(ranked[1].t_score, ranked[2].t_score);
        assert_eq!(dataset.stats().year, 2026);
        assert_eq!(dataset.stats().highest.university_id, "z");
        assert_eq!(dataset.stats().lowest.university_id, "b");
    }

    #[test]
    fn coastline_distance_ranks_descending_with_id_tiebreaks_and_stats() {
        let distance = r#"{
            "schema_version": "1.0.0",
            "universities": [
                {"university_id": "b", "headquarters_campus_id": "main", "coastline_distance_km": 10.0},
                {"university_id": "z", "headquarters_campus_id": "hq", "coastline_distance_km": 40.0},
                {"university_id": "a", "headquarters_campus_id": "main", "coastline_distance_km": 10.0}
            ]
        }"#;
        let dataset = CoastlineDistanceDataset::from_json(DATA, distance).unwrap();
        let ranked = dataset.ranking(None);
        assert_eq!(
            ranked
                .iter()
                .map(|record| (
                    record.rank,
                    record.university_id.as_str(),
                    record.coastline_distance_km
                ))
                .collect::<Vec<_>>(),
            [(1, "z", 40.0), (2, "a", 10.0), (3, "b", 10.0)]
        );
        assert_eq!(ranked[1].t_score, ranked[2].t_score);
        assert_eq!(dataset.stats().farthest.university_id, "z");
        assert_eq!(dataset.stats().closest.university_id, "b");
    }
}
