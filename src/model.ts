// Dataset loaders and ranking/statistics builders powered by Lyren Wasm.

export interface LyrenMath {
  readonly z_score: (arg0: [number, number, number]) => number;
  readonly t_score: (arg0: [number, number, number]) => number;
  readonly clamp: (arg0: [number, number, number]) => number;
  readonly lerp: (arg0: [number, number, number]) => number;
  readonly sq_diff: (arg0: [number, number]) => number;
  readonly mean_add: (arg0: [number, number]) => number;
  readonly variance_add: (arg0: [number, number, number]) => number;
}

export interface Name {
  ja: string;
  en: string;
}

export interface Location {
  prefecture: string;
  city: string;
  address: string;
}

export interface Coordinates {
  latitude: number;
  longitude: number;
}

export interface SourceCampus {
  id: string;
  location?: Location | null;
  coordinates?: Coordinates | null;
  elevation_m?: number | null;
}

export interface SourceUniversity {
  id: string;
  name: Name;
  headquarters_campus_id: string;
  campuses: SourceCampus[];
}

export interface SourceDataset {
  schema_version: string;
  universities: SourceUniversity[];
}

export interface SourcePrecipitationRecord {
  university_id: string;
  headquarters_campus_id: string;
  precipitation_mm: number;
}

export interface SourcePrecipitationDataset {
  schema_version: string;
  year: number;
  universities: SourcePrecipitationRecord[];
}

export interface SourceSatelliteRecord {
  university_id: string;
  satellites: unknown[];
}

export interface SourceSatelliteDataset {
  universities: SourceSatelliteRecord[];
}

export interface SourceAreaRecord {
  university_id: string;
  area_m2: number;
  data_year: number;
}

export interface SourceAreaDataset {
  schema_version: string;
  year: number;
  universities: SourceAreaRecord[];
}

export interface SourceCoastlineDistanceRecord {
  university_id: string;
  headquarters_campus_id: string;
  coastline_distance_km: number;
}

export interface SourceCoastlineDistanceDataset {
  schema_version: string;
  universities: SourceCoastlineDistanceRecord[];
}

export interface BaseRankedUniversity {
  rank: number;
  university_id: string;
  name: Name;
  headquarters_campus_id: string;
  location: Location;
  coordinates: Coordinates;
  t_score: number;
}

export interface ElevationRankedUniversity extends BaseRankedUniversity {
  elevation_m: number;
}

export interface PrecipitationRankedUniversity extends BaseRankedUniversity {
  precipitation_mm: number;
}

export interface CampusCountRankedUniversity extends BaseRankedUniversity {
  campus_count: number;
  base_campus_count: number;
  satellite_campus_count: number;
}

export interface AreaRankedUniversity extends BaseRankedUniversity {
  area_m2: number;
  data_year: number;
}

export interface CoastlineDistanceRankedUniversity extends BaseRankedUniversity {
  coastline_distance_km: number;
}

export interface DatasetResult<Row extends BaseRankedUniversity, Stats> {
  ranked: Row[];
  stats: Stats;
}

export interface ElevationStats {
  schema_version: string;
  university_count: number;
  campus_count: number;
  headquarters_count: number;
  mean_elevation_m: number;
  population_stddev_m: number;
  highest: ElevationRankedUniversity;
  lowest: ElevationRankedUniversity;
}

export interface PrecipitationStats {
  schema_version: string;
  year: number;
  university_count: number;
  campus_count: number;
  headquarters_count: number;
  mean_precipitation_mm: number;
  population_stddev_mm: number;
  highest: PrecipitationRankedUniversity;
  lowest: PrecipitationRankedUniversity;
}

export interface CampusCountStats {
  schema_version: string;
  university_count: number;
  campus_count: number;
  base_campus_count: number;
  satellite_campus_count: number;
  headquarters_count: number;
  mean_campus_count: number;
  population_stddev_campuses: number;
  highest: CampusCountRankedUniversity;
  lowest: CampusCountRankedUniversity;
}

export interface AreaStats {
  schema_version: string;
  year: number;
  university_count: number;
  campus_count: number;
  headquarters_count: number;
  mean_area_m2: number;
  population_stddev_m2: number;
  highest: AreaRankedUniversity;
  lowest: AreaRankedUniversity;
}

export interface CoastlineDistanceStats {
  schema_version: string;
  university_count: number;
  campus_count: number;
  headquarters_count: number;
  mean_coastline_distance_km: number;
  population_stddev_km: number;
  farthest: CoastlineDistanceRankedUniversity;
  closest: CoastlineDistanceRankedUniversity;
}

export interface AllDatasets {
  elevation: DatasetResult<ElevationRankedUniversity, ElevationStats>;
  precipitation: DatasetResult<PrecipitationRankedUniversity, PrecipitationStats>;
  campusCount: DatasetResult<CampusCountRankedUniversity, CampusCountStats>;
  area: DatasetResult<AreaRankedUniversity, AreaStats>;
  coastlineDistance: DatasetResult<CoastlineDistanceRankedUniversity, CoastlineDistanceStats>;
}

function ensureFiniteNumber(value: unknown, message: string): number {
  if (typeof value !== "number" || !Number.isFinite(value)) {
    throw new Error(message);
  }
  return value;
}

function intoBaseRanked(university: SourceUniversity): ElevationRankedUniversity {
  const matches = university.campuses.filter(
    (campus) => campus.id === university.headquarters_campus_id,
  );
  if (matches.length === 0) {
    throw new Error(
      `university ${university.id} has no headquarters campus ${university.headquarters_campus_id}`,
    );
  }
  if (matches.length > 1) {
    throw new Error(
      `university ${university.id} has multiple headquarters campuses with id ${university.headquarters_campus_id}`,
    );
  }
  const campus = matches[0];
  if (!campus.location) {
    throw new Error(
      `headquarters campus ${university.headquarters_campus_id} of university ${university.id} is missing location`,
    );
  }
  if (!campus.coordinates) {
    throw new Error(
      `headquarters campus ${university.headquarters_campus_id} of university ${university.id} is missing coordinates`,
    );
  }
  const elevation_m = ensureFiniteNumber(
    campus.elevation_m,
    `headquarters elevation of university ${university.id} must be finite`,
  );

  return {
    rank: 0,
    university_id: university.id,
    name: { ja: university.name.ja, en: university.name.en },
    headquarters_campus_id: university.headquarters_campus_id,
    location: {
      prefecture: campus.location.prefecture,
      city: campus.location.city,
      address: campus.location.address,
    },
    coordinates: {
      latitude: campus.coordinates.latitude,
      longitude: campus.coordinates.longitude,
    },
    elevation_m,
    t_score: 50.0,
  };
}

function meanAndPopulationStddev(
  values: number[],
  label: string,
  math: LyrenMath,
): { mean: number; stddev: number } {
  const first = values[0];
  const last = values[values.length - 1];
  if (first === last) {
    return { mean: first, stddev: 0.0 };
  }
  const count = values.length;
  const sum = values.reduce((acc, v) => acc + v, 0.0);
  const mean = math.mean_add([sum, count]);
  const sqSum = values.reduce((acc, v) => math.variance_add([acc, v, mean]), 0.0);
  const variance = math.mean_add([sqSum, count]);
  ensureFiniteNumber(mean, `headquarters ${label} statistics must be finite`);
  ensureFiniteNumber(variance, `headquarters ${label} statistics must be finite`);
  return { mean, stddev: Math.sqrt(variance) };
}

function compareDescThenId<T extends { university_id: string }>(
  getValue: (row: T) => number,
): (a: T, b: T) => number {
  return (a, b) => {
    const diff = getValue(b) - getValue(a);
    if (diff !== 0) return diff;
    return a.university_id < b.university_id
      ? -1
      : a.university_id > b.university_id
        ? 1
        : 0;
  };
}

function assignRanksAndTScores<T extends BaseRankedUniversity>(
  ranked: T[],
  getValue: (row: T) => number,
  label: string,
  math: LyrenMath,
): { mean: number; stddev: number } {
  const values = ranked.map(getValue);
  const { mean, stddev } = meanAndPopulationStddev(values, label, math);
  for (let i = 0; i < ranked.length; i++) {
    const row = ranked[i];
    row.rank = i + 1;
    row.t_score = stddev === 0.0 ? 50.0 : math.t_score([getValue(row), mean, stddev]);
    ensureFiniteNumber(
      row.t_score,
      `${label} T-score of university ${row.university_id} must be finite`,
    );
  }
  return { mean, stddev };
}

function createByIdMap<T extends { university_id: string }>(
  records: T[],
  label: string,
  validate?: (record: T) => void,
): Map<string, T> {
  const map = new Map<string, T>();
  for (const record of records) {
    if (validate) validate(record);
    if (map.has(record.university_id)) {
      throw new Error(`duplicate ${label} university id ${record.university_id}`);
    }
    map.set(record.university_id, record);
  }
  return map;
}

export function buildElevationDataset(
  source: SourceDataset,
  math: LyrenMath,
): DatasetResult<ElevationRankedUniversity, ElevationStats> {
  const universityCount = source.universities.length;
  if (universityCount === 0) throw new Error("dataset contains no universities");

  const ids = new Set<string>();
  const ranked: ElevationRankedUniversity[] = [];
  let campusCount = 0;
  for (const university of source.universities) {
    if (ids.has(university.id)) throw new Error(`duplicate university id ${university.id}`);
    ids.add(university.id);
    campusCount += university.campuses.length;
    ranked.push(intoBaseRanked(university));
  }

  ranked.sort(compareDescThenId((r) => r.elevation_m));
  const { mean, stddev } = assignRanksAndTScores(ranked, (r) => r.elevation_m, "elevation", math);

  return {
    ranked,
    stats: {
      schema_version: source.schema_version,
      university_count: universityCount,
      campus_count: campusCount,
      headquarters_count: universityCount,
      mean_elevation_m: mean,
      population_stddev_m: stddev,
      highest: ranked[0],
      lowest: ranked[universityCount - 1],
    },
  };
}

export function buildPrecipitationDataset(
  source: SourceDataset,
  precip: SourcePrecipitationDataset,
  math: LyrenMath,
): DatasetResult<PrecipitationRankedUniversity, PrecipitationStats> {
  const universityCount = source.universities.length;
  if (universityCount === 0) throw new Error("dataset contains no universities");

  const byId = createByIdMap(precip.universities, "precipitation", (r) => {
    ensureFiniteNumber(
      r.precipitation_mm,
      `precipitation of university ${r.university_id} must be finite and non-negative`,
    );
    if (r.precipitation_mm < 0) {
      throw new Error(
        `precipitation of university ${r.university_id} must be finite and non-negative`,
      );
    }
  });

  const ids = new Set<string>();
  const ranked: PrecipitationRankedUniversity[] = [];
  let campusCount = 0;
  for (const university of source.universities) {
    if (ids.has(university.id)) throw new Error(`duplicate university id ${university.id}`);
    ids.add(university.id);
    campusCount += university.campuses.length;
    const base = intoBaseRanked(university);
    const record = byId.get(base.university_id);
    if (!record) {
      throw new Error(`missing precipitation record for university ${base.university_id}`);
    }
    byId.delete(base.university_id);
    if (record.headquarters_campus_id !== base.headquarters_campus_id) {
      throw new Error(
        `headquarters campus mismatch for university ${base.university_id}: expected ${base.headquarters_campus_id}, got ${record.headquarters_campus_id}`,
      );
    }
    ranked.push({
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
  if (byId.size > 0) {
    throw new Error("precipitation dataset contains unknown university ids");
  }

  ranked.sort(compareDescThenId((r) => r.precipitation_mm));
  const { mean, stddev } = assignRanksAndTScores(
    ranked,
    (r) => r.precipitation_mm,
    "precipitation",
    math,
  );

  return {
    ranked,
    stats: {
      schema_version: precip.schema_version,
      year: precip.year,
      university_count: universityCount,
      campus_count: campusCount,
      headquarters_count: universityCount,
      mean_precipitation_mm: mean,
      population_stddev_mm: stddev,
      highest: ranked[0],
      lowest: ranked[universityCount - 1],
    },
  };
}

export function buildCampusCountDataset(
  source: SourceDataset,
  satellites: SourceSatelliteDataset,
  math: LyrenMath,
): DatasetResult<CampusCountRankedUniversity, CampusCountStats> {
  const universityCount = source.universities.length;
  if (universityCount === 0) throw new Error("dataset contains no universities");

  const satById = new Map<string, number>();
  for (const record of satellites.universities) {
    if (satById.has(record.university_id)) {
      throw new Error(`duplicate satellite university id ${record.university_id}`);
    }
    satById.set(record.university_id, record.satellites.length);
  }

  const ids = new Set<string>();
  const ranked: CampusCountRankedUniversity[] = [];
  let totalBaseCount = 0;
  let totalSatelliteCount = 0;
  for (const university of source.universities) {
    if (ids.has(university.id)) throw new Error(`duplicate university id ${university.id}`);
    ids.add(university.id);
    const baseCount = university.campuses.length;
    const base = intoBaseRanked(university);
    const satelliteCount = satById.get(base.university_id);
    if (satelliteCount === undefined) {
      throw new Error(`missing satellite record for university ${base.university_id}`);
    }
    satById.delete(base.university_id);
    totalBaseCount += baseCount;
    totalSatelliteCount += satelliteCount;
    ranked.push({
      rank: 0,
      university_id: base.university_id,
      name: base.name,
      headquarters_campus_id: base.headquarters_campus_id,
      location: base.location,
      coordinates: base.coordinates,
      campus_count: baseCount + satelliteCount,
      base_campus_count: baseCount,
      satellite_campus_count: satelliteCount,
      t_score: 50.0,
    });
  }
  if (satById.size > 0) {
    throw new Error("satellite dataset contains unknown university ids");
  }

  ranked.sort(compareDescThenId((r) => r.campus_count));
  const { mean, stddev } = assignRanksAndTScores(
    ranked,
    (r) => r.campus_count,
    "campus count",
    math,
  );

  return {
    ranked,
    stats: {
      schema_version: source.schema_version,
      university_count: universityCount,
      campus_count: totalBaseCount + totalSatelliteCount,
      base_campus_count: totalBaseCount,
      satellite_campus_count: totalSatelliteCount,
      headquarters_count: universityCount,
      mean_campus_count: mean,
      population_stddev_campuses: stddev,
      highest: ranked[0],
      lowest: ranked[universityCount - 1],
    },
  };
}

export function buildAreaDataset(
  source: SourceDataset,
  area: SourceAreaDataset,
  math: LyrenMath,
): DatasetResult<AreaRankedUniversity, AreaStats> {
  const universityCount = source.universities.length;
  if (universityCount === 0) throw new Error("dataset contains no universities");

  const byId = createByIdMap(area.universities, "area", (r) => {
    if (!Number.isInteger(r.area_m2) || r.area_m2 < 0) {
      throw new Error(`area_m2 of university ${r.university_id} must be a non-negative integer`);
    }
    if (!Number.isInteger(r.data_year) || r.data_year < 0 || r.data_year > 65535) {
      throw new Error(`data_year of university ${r.university_id} must be a valid u16 integer`);
    }
  });

  const ids = new Set<string>();
  const ranked: AreaRankedUniversity[] = [];
  let campusCount = 0;
  for (const university of source.universities) {
    if (ids.has(university.id)) throw new Error(`duplicate university id ${university.id}`);
    ids.add(university.id);
    campusCount += university.campuses.length;
    const base = intoBaseRanked(university);
    const record = byId.get(base.university_id);
    if (!record) throw new Error(`missing area record for university ${base.university_id}`);
    byId.delete(base.university_id);
    ranked.push({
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
  if (byId.size > 0) throw new Error("area dataset contains unknown university ids");

  ranked.sort(compareDescThenId((r) => r.area_m2));
  const { mean, stddev } = assignRanksAndTScores(ranked, (r) => r.area_m2, "area", math);

  return {
    ranked,
    stats: {
      schema_version: area.schema_version,
      year: area.year,
      university_count: universityCount,
      campus_count: campusCount,
      headquarters_count: universityCount,
      mean_area_m2: mean,
      population_stddev_m2: stddev,
      highest: ranked[0],
      lowest: ranked[universityCount - 1],
    },
  };
}

export function buildCoastlineDistanceDataset(
  source: SourceDataset,
  distance: SourceCoastlineDistanceDataset,
  math: LyrenMath,
): DatasetResult<CoastlineDistanceRankedUniversity, CoastlineDistanceStats> {
  const universityCount = source.universities.length;
  if (universityCount === 0) throw new Error("dataset contains no universities");

  const byId = createByIdMap(distance.universities, "coastline distance", (r) => {
    ensureFiniteNumber(
      r.coastline_distance_km,
      `coastline distance of university ${r.university_id} must be finite and non-negative`,
    );
    if (r.coastline_distance_km < 0) {
      throw new Error(
        `coastline distance of university ${r.university_id} must be finite and non-negative`,
      );
    }
  });

  const ids = new Set<string>();
  const ranked: CoastlineDistanceRankedUniversity[] = [];
  let campusCount = 0;
  for (const university of source.universities) {
    if (ids.has(university.id)) throw new Error(`duplicate university id ${university.id}`);
    ids.add(university.id);
    campusCount += university.campuses.length;
    const base = intoBaseRanked(university);
    const record = byId.get(base.university_id);
    if (!record) {
      throw new Error(`missing coastline distance record for university ${base.university_id}`);
    }
    byId.delete(base.university_id);
    if (record.headquarters_campus_id !== base.headquarters_campus_id) {
      throw new Error(
        `headquarters campus mismatch for university ${base.university_id}: expected ${base.headquarters_campus_id}, got ${record.headquarters_campus_id}`,
      );
    }
    ranked.push({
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
  if (byId.size > 0) {
    throw new Error("coastline distance dataset contains unknown university ids");
  }

  ranked.sort(compareDescThenId((r) => r.coastline_distance_km));
  const { mean, stddev } = assignRanksAndTScores(
    ranked,
    (r) => r.coastline_distance_km,
    "coastline distance",
    math,
  );

  return {
    ranked,
    stats: {
      schema_version: distance.schema_version,
      university_count: universityCount,
      campus_count: campusCount,
      headquarters_count: universityCount,
      mean_coastline_distance_km: mean,
      population_stddev_km: stddev,
      farthest: ranked[0],
      closest: ranked[universityCount - 1],
    },
  };
}
