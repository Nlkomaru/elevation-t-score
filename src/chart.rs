use std::{fmt, fmt::Write as _};

use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use font8x8::{UnicodeFonts, BASIC_FONTS};

use crate::{
    model::{
        AreaRankedUniversity, CampusCountRankedUniversity, CoastlineDistanceRankedUniversity,
        PrecipitationRankedUniversity, RankedUniversity,
    },
    Language,
};

type Color = [u8; 3];
const INK: Color = [22, 35, 55];
const MUTED: Color = [67, 82, 102];
const WHITE: Color = [255, 255, 255];
const STRIPE: Color = [239, 244, 250];
const RULE: Color = [193, 205, 220];
const POSITIVE: Color = [0, 108, 116];
const NEGATIVE: Color = [159, 60, 35];

const PAD: usize = 16;
const GLYPH: usize = 8;
const NAME_X: usize = PAD + 6 * GLYPH;
const PLOT_WIDTH: usize = 320;
const ROW_TOP: usize = 94;
const ROW_HEIGHT: usize = 18;
const ROW_TEXT: usize = 5;
const SCORE_WIDTH: usize = 9 * GLYPH;
const ELEV_WIDTH: usize = 8 * GLYPH;

const JAPANESE_FONT: &[u8] = include_bytes!("../assets/NotoSansJP-subset.ttf");
const JAPANESE_NAME_SIZE: f32 = 14.0;
const JAPANESE_ROW_BASELINE: usize = 13;
const JAPANESE_TITLE: &str = "大学の標高ランキング";
const JAPANESE_SUBTITLE: &str = "標高の偏差値（平均50、標準偏差10）";
const JAPANESE_RANK: &str = "順位";
const JAPANESE_NAME: &str = "大学";
const JAPANESE_SCALE: &str = "偏差値の目盛り";
const JAPANESE_SCORE: &str = "偏差値";
const JAPANESE_ELEVATION: &str = "標高 (m)";
const JAPANESE_EMPTY: &str = "該当する大学なし";
const JAPANESE_PRECIP_TITLE: &str = "大学の2026年年間降水量ランキング";
const JAPANESE_PRECIP_SUBTITLE: &str = "2026年年間降水量の偏差値（平均50、標準偏差10）";
const JAPANESE_PRECIP_VALUE: &str = "降水量 (mm)";
const JAPANESE_CAMPUS_TITLE: &str = "大学のキャンパス数ランキング";
const JAPANESE_CAMPUS_SUBTITLE: &str = "キャンパス数の偏差値（平均50、標準偏差10）";
const JAPANESE_CAMPUS_VALUE: &str = "キャンパス数";
const JAPANESE_AREA_TITLE: &str = "大学の総面積ランキング";
const JAPANESE_AREA_SUBTITLE: &str = "保有土地総面積の偏差値（平均50、標準偏差10）";
const JAPANESE_AREA_VALUE: &str = "面積 (km2)";
const JAPANESE_COAST_TITLE: &str = "大学の海岸線距離ランキング";
const JAPANESE_COAST_SUBTITLE: &str = "海岸線からの距離の偏差値（平均50、標準偏差10）";
const JAPANESE_COAST_VALUE: &str = "距離 (km)";

enum ValueFormat {
    Integer,
    OneDecimal,
    TwoDecimals,
}

struct ChartLabels {
    title_ja: &'static str,
    subtitle_ja: &'static str,
    value_ja: &'static str,
    title_en: &'static str,
    subtitle_en: &'static str,
    value_en: &'static str,
    value_format: ValueFormat,
}

const ELEVATION_LABELS: ChartLabels = ChartLabels {
    title_ja: JAPANESE_TITLE,
    subtitle_ja: JAPANESE_SUBTITLE,
    value_ja: JAPANESE_ELEVATION,
    title_en: "University elevation rankings",
    subtitle_en: "Elevation T-score (unitless) | Mean 50, SD 10",
    value_en: "ELEV (M)",
    value_format: ValueFormat::OneDecimal,
};

const PRECIPITATION_LABELS: ChartLabels = ChartLabels {
    title_ja: JAPANESE_PRECIP_TITLE,
    subtitle_ja: JAPANESE_PRECIP_SUBTITLE,
    value_ja: JAPANESE_PRECIP_VALUE,
    title_en: "University 2026 precipitation rankings",
    subtitle_en: "2026 annual precipitation T-score | Mean 50, SD 10",
    value_en: "RAIN (MM)",
    value_format: ValueFormat::OneDecimal,
};

const CAMPUS_COUNT_LABELS: ChartLabels = ChartLabels {
    title_ja: JAPANESE_CAMPUS_TITLE,
    subtitle_ja: JAPANESE_CAMPUS_SUBTITLE,
    value_ja: JAPANESE_CAMPUS_VALUE,
    title_en: "University campus count rankings",
    subtitle_en: "Campus count T-score | Mean 50, SD 10",
    value_en: "CAMPUSES",
    value_format: ValueFormat::Integer,
};

const AREA_LABELS: ChartLabels = ChartLabels {
    title_ja: JAPANESE_AREA_TITLE,
    subtitle_ja: JAPANESE_AREA_SUBTITLE,
    value_ja: JAPANESE_AREA_VALUE,
    title_en: "University total land area rankings",
    subtitle_en: "Total land area T-score | Mean 50, SD 10",
    value_en: "AREA(KM2)",
    value_format: ValueFormat::TwoDecimals,
};

const COASTLINE_LABELS: ChartLabels = ChartLabels {
    title_ja: JAPANESE_COAST_TITLE,
    subtitle_ja: JAPANESE_COAST_SUBTITLE,
    value_ja: JAPANESE_COAST_VALUE,
    title_en: "University coastline distance rankings",
    subtitle_en: "Coastline distance T-score | Mean 50, SD 10",
    value_en: "DIST (KM)",
    value_format: ValueFormat::TwoDecimals,
};

struct ChartRow<'a> {
    rank: usize,
    name_ja: &'a str,
    name_en: &'a str,
    t_score: f64,
    value: f64,
}

fn japanese_font() -> Result<FontRef<'static>, png::EncodingError> {
    FontRef::try_from_slice(JAPANESE_FONT).map_err(|err| std::io::Error::other(err).into())
}

fn japanese_width(font: &FontRef<'_>, text: &str) -> usize {
    let scaled = font.as_scaled(JAPANESE_NAME_SIZE);
    text.chars()
        .map(|c| scaled.h_advance(scaled.glyph_id(c)))
        .sum::<f32>()
        .ceil() as usize
}

fn name_column_width(rows: &[ChartRow<'_>]) -> usize {
    rows.iter()
        .map(|row| row.name_en.chars().count())
        .max()
        .unwrap_or_default()
        .max("UNIVERSITY".len())
        * GLYPH
}

pub(crate) fn render(
    rows: &[RankedUniversity],
    language: Language,
) -> Result<Vec<u8>, png::EncodingError> {
    let chart_rows: Vec<ChartRow<'_>> = rows
        .iter()
        .map(|row| ChartRow {
            rank: row.rank,
            name_ja: &row.name.ja,
            name_en: &row.name.en,
            t_score: row.t_score,
            value: row.elevation_m,
        })
        .collect();
    render_rows(&chart_rows, language, &ELEVATION_LABELS)
}

pub(crate) fn render_precipitation(
    rows: &[PrecipitationRankedUniversity],
    language: Language,
) -> Result<Vec<u8>, png::EncodingError> {
    let chart_rows: Vec<ChartRow<'_>> = rows
        .iter()
        .map(|row| ChartRow {
            rank: row.rank,
            name_ja: &row.name.ja,
            name_en: &row.name.en,
            t_score: row.t_score,
            value: row.precipitation_mm,
        })
        .collect();
    render_rows(&chart_rows, language, &PRECIPITATION_LABELS)
}

pub(crate) fn render_campus_count(
    rows: &[CampusCountRankedUniversity],
    language: Language,
) -> Result<Vec<u8>, png::EncodingError> {
    let chart_rows: Vec<ChartRow<'_>> = rows
        .iter()
        .map(|row| ChartRow {
            rank: row.rank,
            name_ja: &row.name.ja,
            name_en: &row.name.en,
            t_score: row.t_score,
            value: row.campus_count as f64,
        })
        .collect();
    render_rows(&chart_rows, language, &CAMPUS_COUNT_LABELS)
}

pub(crate) fn render_area(
    rows: &[AreaRankedUniversity],
    language: Language,
) -> Result<Vec<u8>, png::EncodingError> {
    let chart_rows: Vec<ChartRow<'_>> = rows
        .iter()
        .map(|row| ChartRow {
            rank: row.rank,
            name_ja: &row.name.ja,
            name_en: &row.name.en,
            t_score: row.t_score,
            value: row.area_m2 as f64 / 1_000_000.0,
        })
        .collect();
    render_rows(&chart_rows, language, &AREA_LABELS)
}

pub(crate) fn render_coastline_distance(
    rows: &[CoastlineDistanceRankedUniversity],
    language: Language,
) -> Result<Vec<u8>, png::EncodingError> {
    let chart_rows: Vec<ChartRow<'_>> = rows
        .iter()
        .map(|row| ChartRow {
            rank: row.rank,
            name_ja: &row.name.ja,
            name_en: &row.name.en,
            t_score: row.t_score,
            value: row.coastline_distance_km,
        })
        .collect();
    render_rows(&chart_rows, language, &COASTLINE_LABELS)
}

fn render_rows(
    rows: &[ChartRow<'_>],
    language: Language,
    labels: &ChartLabels,
) -> Result<Vec<u8>, png::EncodingError> {
    let japanese = match language {
        Language::English => None,
        Language::Japanese => Some(japanese_font()?),
    };
    let name_width = if let Some(font) = &japanese {
        rows.iter()
            .map(|row| japanese_width(font, row.name_ja))
            .max()
            .unwrap_or_else(|| japanese_width(font, JAPANESE_EMPTY))
            .max(japanese_width(font, JAPANESE_NAME))
    } else {
        name_column_width(rows)
    };
    let plot_x = NAME_X + name_width + PAD;
    let score_x = plot_x + PLOT_WIDTH + PAD;
    let value_x = score_x + SCORE_WIDTH + PAD;
    let last_y = ROW_TOP + rows.len().max(1) * ROW_HEIGHT;
    let mut image = Image::new(value_x + ELEV_WIDTH + PAD, last_y + 30);
    let scale = Scale::new(rows.iter().map(|row| row.t_score));
    let zero = plot_x + scale.offset(0.0);

    if let Some(font) = &japanese {
        image.japanese_text(font, PAD, 33, 24.0, INK, labels.title_ja)?;
        image.japanese_text(font, PAD, 50, 14.0, MUTED, labels.subtitle_ja)?;
        for (x, label) in [
            (PAD, JAPANESE_RANK),
            (NAME_X, JAPANESE_NAME),
            (plot_x, JAPANESE_SCALE),
            (score_x, JAPANESE_SCORE),
            (value_x, labels.value_ja),
        ] {
            image.japanese_text(font, x, 85, JAPANESE_NAME_SIZE, MUTED, label)?;
        }
    } else {
        image.text(PAD, 15, 2, INK, labels.title_en);
        image.text(PAD, 40, 1, MUTED, labels.subtitle_en);
        image.text(PAD, 76, 1, MUTED, "RANK");
        image.text(NAME_X, 76, 1, MUTED, "UNIVERSITY");
        image.text(plot_x, 76, 1, MUTED, "T-SCORE SCALE");
        image.text(score_x, 76, 1, MUTED, "T-SCORE");
        image.text(value_x, 76, 1, MUTED, labels.value_en);
    }
    image.rect(PAD, ROW_TOP - 2, image.width - 2 * PAD, 1, RULE);

    if rows.is_empty() {
        if let Some(font) = &japanese {
            image.japanese_text(
                font,
                NAME_X,
                ROW_TOP + JAPANESE_ROW_BASELINE,
                JAPANESE_NAME_SIZE,
                INK,
                JAPANESE_EMPTY,
            )?;
        } else {
            image.text(NAME_X, ROW_TOP + ROW_TEXT, 1, INK, "No universities");
        }
    }
    for (i, row) in rows.iter().enumerate() {
        let y = ROW_TOP + i * ROW_HEIGHT;
        if i % 2 == 0 {
            image.rect(PAD, y, image.width - 2 * PAD, ROW_HEIGHT, STRIPE);
        }
        image.rect(zero, y, 1, ROW_HEIGHT, RULE);
        let end = plot_x + scale.offset(row.t_score);
        if end != zero {
            let color = if row.t_score < 0.0 {
                NEGATIVE
            } else {
                POSITIVE
            };
            image.rect(end.min(zero), y + 4, end.abs_diff(zero), 10, color);
        }
        let _ = write!(image.pen(PAD, y + ROW_TEXT, 1, INK), "{}", row.rank);
        if let Some(font) = &japanese {
            image.japanese_text(
                font,
                NAME_X,
                y + JAPANESE_ROW_BASELINE,
                JAPANESE_NAME_SIZE,
                INK,
                row.name_ja,
            )?;
        } else {
            image.text(NAME_X, y + ROW_TEXT, 1, INK, row.name_en);
        }
        let _ = write!(
            image.pen(score_x, y + ROW_TEXT, 1, INK),
            "{:.2}",
            row.t_score
        );
        match labels.value_format {
            ValueFormat::Integer => {
                let _ = write!(image.pen(value_x, y + ROW_TEXT, 1, INK), "{:.0}", row.value);
            }
            ValueFormat::OneDecimal => {
                let _ = write!(image.pen(value_x, y + ROW_TEXT, 1, INK), "{:.1}", row.value);
            }
            ValueFormat::TwoDecimals => {
                let _ = write!(image.pen(value_x, y + ROW_TEXT, 1, INK), "{:.2}", row.value);
            }
        }
    }
    image.rect(plot_x, last_y, PLOT_WIDTH + 1, 1, RULE);
    image.rect(plot_x, last_y, 1, 4, MUTED);
    image.rect(plot_x + PLOT_WIDTH, last_y, 1, 4, MUTED);
    let _ = write!(image.pen(plot_x, last_y + 8, 1, MUTED), "{}", scale.min);
    let _ = write!(
        image.pen(plot_x + PLOT_WIDTH - 2 * GLYPH, last_y + 8, 1, MUTED),
        "{}",
        scale.max
    );
    if scale.min < 0.0 {
        image.rect(zero, last_y, 1, 4, MUTED);
        image.text(zero, last_y + 8, 1, MUTED, "0");
    }

    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, image.width as u32, image.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&image.pixels)?;
    writer.finish()?;
    Ok(png)
}

struct Scale {
    min: f64,
    max: f64,
}

impl Scale {
    fn new(scores: impl Iterator<Item = f64>) -> Self {
        let (min, max) = scores.fold((0.0_f64, 50.0_f64), |(min, max), score| {
            (min.min(score), max.max(score))
        });
        Self {
            // Avoid displaying negative zero when all scores are nonnegative.
            min: if min < 0.0 {
                (min / 10.0).floor() * 10.0
            } else {
                0.0
            },
            max: (max / 10.0).ceil() * 10.0,
        }
    }

    fn offset(&self, score: f64) -> usize {
        ((score - self.min) / (self.max - self.min) * PLOT_WIDTH as f64).round() as usize
    }
}

struct Image {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Image {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![WHITE[0]; width * height * 3],
        }
    }

    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: Color) {
        let x_end = (x + w).min(self.width);
        let y_end = (y + h).min(self.height);
        if x >= x_end || y >= y_end {
            return;
        }
        for y in y..y_end {
            let start = (y * self.width + x) * 3;
            let end = (y * self.width + x_end) * 3;
            for pixel in self.pixels[start..end].chunks_exact_mut(3) {
                pixel.copy_from_slice(&color);
            }
        }
    }

    fn pen(&mut self, x: usize, y: usize, size: usize, color: Color) -> Pen<'_> {
        Pen {
            image: self,
            x,
            y,
            size,
            color,
        }
    }

    fn text(&mut self, x: usize, y: usize, size: usize, color: Color, text: &str) {
        let _ = self.pen(x, y, size, color).write_str(text);
    }

    fn japanese_text(
        &mut self,
        font: &FontRef<'_>,
        x: usize,
        baseline: usize,
        size: f32,
        color: Color,
        text: &str,
    ) -> Result<(), png::EncodingError> {
        let scale = PxScale::from(size);
        let scaled = font.as_scaled(scale);
        let mut x = x as f32;
        for c in text.chars() {
            let id = scaled.glyph_id(c);
            let glyph = id.with_scale_and_position(scale, point(x, baseline as f32));
            let outline = font.outline_glyph(glyph);
            if id.0 == 0 || (outline.is_none() && !c.is_whitespace()) {
                return Err(std::io::Error::other(format!(
                    "missing glyph {c:?} in Japanese chart font"
                ))
                .into());
            }
            if let Some(outline) = outline {
                let bounds = outline.px_bounds();
                outline.draw(|dx, dy, coverage| {
                    let px = bounds.min.x as i32 + dx as i32;
                    let py = bounds.min.y as i32 + dy as i32;
                    if px < 0 || py < 0 || px as usize >= self.width || py as usize >= self.height {
                        return;
                    }
                    let start = (py as usize * self.width + px as usize) * 3;
                    for (channel, ink) in self.pixels[start..start + 3].iter_mut().zip(color) {
                        let background = f32::from(*channel);
                        *channel =
                            (background + (f32::from(ink) - background) * coverage).round() as u8;
                    }
                });
            }
            x += scaled.h_advance(id);
        }
        Ok(())
    }
}

struct Pen<'a> {
    image: &'a mut Image,
    x: usize,
    y: usize,
    size: usize,
    color: Color,
}

impl fmt::Write for Pen<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for c in text.chars() {
            let c = ascii(c);
            if let Some(glyph) = BASIC_FONTS.get(c) {
                for (dy, bits) in glyph.into_iter().enumerate() {
                    for dx in 0..GLYPH {
                        if bits & (1 << dx) != 0 {
                            self.image.rect(
                                self.x + dx * self.size,
                                self.y + dy * self.size,
                                self.size,
                                self.size,
                                self.color,
                            );
                        }
                    }
                }
            }
            self.x += GLYPH * self.size;
        }
        Ok(())
    }
}

fn ascii(c: char) -> char {
    match c {
        ' '..='~' => c,
        '‘' | '’' | 'ʻ' | 'ʼ' => '\'',
        '“' | '”' => '"',
        '‐' | '‑' | '–' | '—' | '−' => '-',
        '\u{ff01}'..='\u{ff5e}' => (c as u32 - 0xfee0) as u8 as char,
        c if c.is_whitespace() => ' ',
        _ => '?',
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;
    use crate::model::{Coordinates, Dataset, Location, Name};

    fn decode(rows: &[RankedUniversity]) -> Image {
        decode_language(rows, Language::English)
    }

    fn decode_language(rows: &[RankedUniversity], language: Language) -> Image {
        let encoded = render(rows, language).unwrap();
        let mut reader = png::Decoder::new(Cursor::new(encoded)).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert_eq!(info.color_type, png::ColorType::Rgb);
        assert_eq!(info.bit_depth, png::BitDepth::Eight);
        assert_eq!(info.buffer_size(), pixels.len());
        Image {
            width: info.width as usize,
            height: info.height as usize,
            pixels,
        }
    }

    fn pixel(image: &Image, x: usize, y: usize) -> Color {
        assert!(x < image.width && y < image.height);
        let start = (y * image.width + x) * 3;
        [
            image.pixels[start],
            image.pixels[start + 1],
            image.pixels[start + 2],
        ]
    }

    fn assert_text(image: &Image, x: usize, y: usize, text: &str, color: Color, background: Color) {
        for (i, c) in text.chars().enumerate() {
            for (dy, bits) in BASIC_FONTS.get(ascii(c)).unwrap().into_iter().enumerate() {
                for dx in 0..GLYPH {
                    let expected = if bits & (1 << dx) != 0 {
                        color
                    } else {
                        background
                    };
                    assert_eq!(pixel(image, x + i * GLYPH + dx, y + dy), expected);
                }
            }
        }
    }

    fn assert_label(image: &Image, x: usize, y: usize, text: &str, background: Color) {
        assert_text(image, x, y, text, INK, background);
    }

    fn ink_mask(image: &Image, x: usize, y: usize) -> Vec<bool> {
        let mut mask = Vec::with_capacity(ELEV_WIDTH * 8);
        for dx in 0..ELEV_WIDTH {
            for dy in 0..8 {
                mask.push(pixel(image, x + dx, y + dy) == INK);
            }
        }
        mask
    }

    #[test]
    fn png_contains_all_ranked_rows_in_a_compact_image() {
        let dataset = Dataset::from_json(include_str!("../national-universities.json")).unwrap();
        let rows = dataset.ranking(None);
        let image = decode(rows);
        let single = decode(dataset.ranking(Some(1)));
        assert_eq!(rows.len(), 85);
        assert_eq!(image.height - single.height, 84 * ROW_HEIGHT);
        assert_eq!(
            image.width,
            NAME_X
                + name_column_width(
                    &rows
                        .iter()
                        .map(|row| ChartRow {
                            rank: row.rank,
                            name_ja: &row.name.ja,
                            name_en: &row.name.en,
                            t_score: row.t_score,
                            value: row.elevation_m,
                        })
                        .collect::<Vec<_>>()
                )
                + PAD
                + PLOT_WIDTH
                + PAD
                + SCORE_WIDTH
                + PAD
                + ELEV_WIDTH
                + PAD
        );
        assert!(image.height < 1800);

        let elev_x = image.width - ELEV_WIDTH - PAD;
        let score_x = elev_x - PAD - SCORE_WIDTH;
        let plot_x = score_x - PAD - PLOT_WIDTH;
        assert_text(&image, elev_x, 76, "ELEV (M)", MUTED, WHITE);
        let scale = Scale::new(rows.iter().map(|row| row.t_score));
        for (i, row) in rows.iter().enumerate() {
            let y = ROW_TOP + i * ROW_HEIGHT;
            let background = if i % 2 == 0 { STRIPE } else { WHITE };
            assert_eq!(pixel(&image, NAME_X, y), background);
            assert_label(&image, PAD, y + ROW_TEXT, &row.rank.to_string(), background);
            assert_label(&image, NAME_X, y + ROW_TEXT, &row.name.en, background);
            assert_label(
                &image,
                score_x,
                y + ROW_TEXT,
                &format!("{:.2}", row.t_score),
                background,
            );
            assert_label(
                &image,
                elev_x,
                y + ROW_TEXT,
                &format!("{:.1}", row.elevation_m),
                background,
            );
            let zero = scale.offset(0.0);
            let end = scale.offset(row.t_score);
            if zero != end {
                let color = if end < zero { NEGATIVE } else { POSITIVE };
                assert_eq!(pixel(&image, plot_x + end.min(zero), y + 4), color);
                assert_eq!(pixel(&image, plot_x + end.max(zero) - 1, y + 13), color);
            }
        }

        let elevations = rows
            .iter()
            .map(|row| format!("{:.1}", row.elevation_m))
            .collect::<std::collections::BTreeSet<_>>();
        assert!(elevations.len() > 50);
        assert_ne!(
            ink_mask(&image, elev_x, ROW_TOP + ROW_TEXT),
            ink_mask(
                &image,
                elev_x,
                ROW_TOP + (rows.len() - 1) * ROW_HEIGHT + ROW_TEXT
            )
        );
    }

    #[test]
    fn japanese_png_draws_the_official_name_and_original_rank_for_one_university() {
        let dataset = Dataset::from_json(include_str!("../national-universities.json")).unwrap();
        let row = dataset
            .ranking(None)
            .iter()
            .find(|row| row.university_id == "science-tokyo")
            .unwrap();
        assert_eq!(row.name.ja, "東京科学大学");
        let image = decode_language(std::slice::from_ref(row), Language::Japanese);
        assert_eq!(image.height, ROW_TOP + ROW_HEIGHT + 30);

        let ink = |x, y, width, height, background| {
            (y..y + height)
                .flat_map(|py| {
                    let image = &image;
                    (x..x + width).map(move |px| pixel(image, px, py) != background)
                })
                .collect::<Vec<_>>()
        };
        assert!(ink(PAD, 12, 100, 24, WHITE).into_iter().any(|drawn| drawn));
        assert!(ink(PAD, 72, 30, 18, WHITE).into_iter().any(|drawn| drawn));
        let font = japanese_font().unwrap();
        let cell = japanese_width(&font, "東");
        let first = ink(NAME_X, ROW_TOP, cell, ROW_HEIGHT, STRIPE);
        let second = ink(NAME_X + cell, ROW_TOP, cell, ROW_HEIGHT, STRIPE);
        assert!(first.iter().filter(|&&drawn| drawn).count() > 15);
        assert!(second.iter().filter(|&&drawn| drawn).count() > 15);
        assert_ne!(first, second);
        assert_label(
            &image,
            PAD,
            ROW_TOP + ROW_TEXT,
            &row.rank.to_string(),
            STRIPE,
        );
        let elev_x = image.width - ELEV_WIDTH - PAD;
        let score_x = elev_x - PAD - SCORE_WIDTH;
        assert_label(
            &image,
            score_x,
            ROW_TOP + ROW_TEXT,
            &format!("{:.2}", row.t_score),
            STRIPE,
        );
        assert_label(
            &image,
            elev_x,
            ROW_TOP + ROW_TEXT,
            &format!("{:.1}", row.elevation_m),
            STRIPE,
        );
    }

    #[test]
    fn japanese_font_has_outlines_for_every_official_name() {
        let dataset = Dataset::from_json(include_str!("../national-universities.json")).unwrap();
        let font = japanese_font().unwrap();
        for row in dataset.ranking(None) {
            for c in row.name.ja.chars().filter(|c| !c.is_whitespace()) {
                let id = font.glyph_id(c);
                assert_ne!(id.0, 0, "missing {c:?} for {}", row.university_id);
                assert!(font.outline(id).is_some(), "no outline for {c:?}");
            }
        }
    }

    #[test]
    fn negative_t_scores_render_left_of_zero() {
        fn fixture(rank: usize, name: &str, t_score: f64, elevation_m: f64) -> RankedUniversity {
            RankedUniversity {
                rank,
                university_id: format!("id-{rank}"),
                name: Name {
                    ja: "大学".into(),
                    en: name.into(),
                },
                headquarters_campus_id: "main".into(),
                location: Location {
                    prefecture: "Tokyo".into(),
                    city: "Chiyoda".into(),
                    address: "1-1".into(),
                },
                coordinates: Coordinates {
                    latitude: 35.0,
                    longitude: 139.0,
                },
                elevation_m,
                t_score,
            }
        }

        let rows = [
            fixture(1, "Alpha", -15.0, -12.34),
            fixture(2, "Beta", 60.0, 68.26),
        ];
        let image = decode(&rows);
        let elev_x = image.width - ELEV_WIDTH - PAD;
        let score_x = elev_x - PAD - SCORE_WIDTH;
        let plot_x = score_x - PAD - PLOT_WIDTH;
        let scale = Scale::new(rows.iter().map(|row| row.t_score));
        let zero = scale.offset(0.0);
        let end = scale.offset(-15.0);
        assert_eq!((zero, end), (80, 20));
        assert_eq!(pixel(&image, plot_x + end, ROW_TOP + 4), NEGATIVE);
        assert_eq!(pixel(&image, plot_x + zero - 1, ROW_TOP + 13), NEGATIVE);
        assert_eq!(pixel(&image, plot_x + zero, ROW_TOP), RULE);
        assert_eq!(
            pixel(&image, plot_x + zero, ROW_TOP + ROW_HEIGHT + 4),
            POSITIVE
        );
        assert_eq!(
            pixel(&image, plot_x + PLOT_WIDTH - 1, ROW_TOP + ROW_HEIGHT + 13),
            POSITIVE
        );
        assert_label(&image, elev_x, ROW_TOP + ROW_TEXT, "-12.3", STRIPE);
        assert_label(
            &image,
            elev_x,
            ROW_TOP + ROW_HEIGHT + ROW_TEXT,
            "68.3",
            WHITE,
        );
        assert_ne!(
            ink_mask(&image, elev_x, ROW_TOP + ROW_TEXT),
            ink_mask(&image, elev_x, ROW_TOP + ROW_HEIGHT + ROW_TEXT)
        );
    }

    #[test]
    fn scale_supports_negative_zero_and_empty_rankings() {
        let scale = Scale::new([-15.0, 0.0, 60.0].into_iter());
        assert_eq!((scale.min, scale.max), (-20.0, 60.0));
        assert_eq!(scale.offset(-15.0), 20);
        assert_eq!(scale.offset(0.0), 80);
        assert_eq!(scale.offset(60.0), PLOT_WIDTH);
        assert_eq!(Scale::new([0.0].into_iter()).offset(0.0), 0);
        let empty = decode(&[]);
        assert_label(&empty, NAME_X, ROW_TOP + ROW_TEXT, "No universities", WHITE);
    }

    #[test]
    fn punctuation_keeps_ascii_label_spacing() {
        let normalized = "Women’s—University（Tokyo）\u{a0}‘A’"
            .chars()
            .map(ascii)
            .collect::<String>();
        assert_eq!(normalized, "Women's-University(Tokyo) 'A'");
    }
}
