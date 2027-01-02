// Dataset loaders and ranking/statistics builders powered by Lyren Wasm.

function ensureFiniteNumber(value, message) {
  if (typeof value !== "number" || !Number.isFinite(value)) {
    throw new Error(message);
  }
  return value;
}

function intoBaseRanked(university) {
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
  ensureFiniteNumber(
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
    elevation_m: campus.elevation_m,
    t_score: 50.0,
  };
}

function meanAndPopulationStddev(values, label, math) {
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

function compareDescThenId(getValue) {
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

function assignRanksAndTScores(ranked, getValue, label, math) {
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

function createByIdMap(records, label, validate) {
  const map = new Map();
  for (const record of records) {
    if (validate) validate(record);
    if (map.has(record.university_id)) {
      throw new Error(`duplicate ${label} university id ${record.university_id}`);
    }
    map.set(record.university_id, record);
  }
  return map;
}

export function buildElevationDataset(source, math) {
  const universityCount = source.universities.length;
  if (universityCount === 0) throw new Error("dataset contains no universities");

  const ids = new Set();
  const ranked = [];
  let campusCount = 0;
  for (const university of source.universities) {
    if (ids.has(university.id)) throw new Error(`duplicate university id ${university.id}`);
    ids.add(university.id);
    campusCount += university.campuses.length;
    ranked.push(intoBaseRanked(university));
  }

  ranked.sort(compareDescThenId((r) => r.elevation_m));
  const { mean, stddev } = assignRanksAndTScores(
    ranked,
    (r) => r.elevation_m,
    "elevation",
    math,
  );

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

export function buildPrecipitationDataset(source, precip, math) {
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

  const ids = new Set();
  const ranked = [];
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

export function buildCampusCountDataset(source, satellites, math) {
  const universityCount = source.universities.length;
  if (universityCount === 0) throw new Error("dataset contains no universities");

  const satById = new Map();
  for (const record of satellites.universities) {
    if (satById.has(record.university_id)) {
      throw new Error(`duplicate satellite university id ${record.university_id}`);
    }
    satById.set(record.university_id, record.satellites.length);
  }

  const ids = new Set();
  const ranked = [];
  let totalBaseCount = 0;
  let totalSatelliteCount = 0;
  for (const university of source.universities) {
    if (ids.has(university.id)) throw new Error(`duplicate university id ${university.id}`);
    ids.add(university.id);
    const baseCount = university.campuses.length;
    const base = intoBaseRanked(university);
    if (!satById.has(base.university_id)) {
      throw new Error(`missing satellite record for university ${base.university_id}`);
    }
    const satelliteCount = satById.get(base.university_id);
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

export function buildAreaDataset(source, area, math) {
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
  const ids = new Set();
  const ranked = [];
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

export function buildCoastlineDistanceDataset(source, distance, math) {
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

  const ids = new Set();
  const ranked = [];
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
