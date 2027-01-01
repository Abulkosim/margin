use super::digits::{Glyph, GLYPHS};
use super::ring::{tier, IconStyle, Pixel, Tier, DARK, LIGHT, SAMPLES};

pub const MAX_CELLS: usize = 4;

const BAR_HEIGHT: f64 = 22.0;
const BAR_CELL: f64 = 21.0;
const BAR_GAP: f64 = 7.0;
const BAR_TOP: f64 = 3.0;
const SQUARE: f64 = 16.0;
const FONT: f64 = 12.5;
const BASELINE: f64 = 10.2;
const METER_TOP: f64 = 13.0;
const METER_HEIGHT: f64 = 2.2;
const TRACK_ALPHA: f64 = 0.35;
const STALE_ALPHA: f64 = 0.55;
const TASKBAR_STALE_ALPHA: f64 = 0.7;
const LESS: usize = 10;
const DASH_WIDTH: f64 = 6.0;
const DASH_HEIGHT: f64 = 1.4;
const DASH_TOP: f64 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub remaining: Option<f64>,
    pub stale: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Text,
    Fill,
    Track,
}

struct Layout {
    unit: f64,
    top: f64,
    cell: f64,
    gap: f64,
    cells: usize,
}

impl Layout {
    fn new(height: u32, cells: usize, square: bool) -> Self {
        let height = f64::from(height);
        if square {
            Self {
                unit: height / SQUARE,
                top: 0.0,
                cell: height,
                gap: 0.0,
                cells: cells.min(1),
            }
        } else {
            let unit = height / BAR_HEIGHT;
            Self {
                unit,
                top: BAR_TOP * unit,
                cell: (BAR_CELL * unit).round(),
                gap: (BAR_GAP * unit).round(),
                cells: cells.min(MAX_CELLS),
            }
        }
    }

    fn width(&self) -> u32 {
        let cells = self.cells.max(1) as f64;
        (cells * self.cell + (cells - 1.0) * self.gap) as u32
    }

    fn left(&self, index: usize) -> f64 {
        index as f64 * (self.cell + self.gap)
    }
}

pub fn label(amount: f64) -> String {
    if amount > 0.0 && amount < 1.0 {
        "<1".into()
    } else {
        format!("{:.0}", amount.floor())
    }
}

fn glyphs(amount: f64) -> Vec<&'static Glyph> {
    label(amount.clamp(0.0, 100.0))
        .bytes()
        .map(|byte| match byte {
            b'0'..=b'9' => &GLYPHS[usize::from(byte - b'0')],
            _ => &GLYPHS[LESS],
        })
        .collect()
}

fn dash(layout: &Layout, index: usize) -> Vec<[f64; 4]> {
    let width = (DASH_WIDTH * layout.unit).round();
    let height = (DASH_HEIGHT * layout.unit).round().max(1.0);
    let left = (layout.left(index) + (layout.cell - width) / 2.0).round();
    let top = (layout.top + DASH_TOP * layout.unit).round();
    let (right, bottom) = (left + width, top + height);
    vec![
        [left, top, left, bottom],
        [left, bottom, right, bottom],
        [right, bottom, right, top],
        [right, top, left, top],
    ]
}

fn edges(layout: &Layout, index: usize, remaining: Option<f64>) -> Vec<[f64; 4]> {
    let Some(amount) = remaining else {
        return dash(layout, index);
    };
    let glyphs = glyphs(amount);
    let advance: f64 = glyphs.iter().map(|glyph| glyph.advance).sum();
    let size = (FONT * layout.unit).min(layout.cell / advance);
    let baseline = (layout.top + BASELINE * layout.unit).round();
    let mut pen = layout.left(index) + (layout.cell - advance * size) / 2.0;
    let mut edges = Vec::new();
    for glyph in glyphs {
        for contour in glyph.contours {
            for (at, start) in contour.iter().enumerate() {
                let end = contour[(at + 1) % contour.len()];
                edges.push([
                    pen + start[0] * size,
                    baseline - start[1] * size,
                    pen + end[0] * size,
                    baseline - end[1] * size,
                ]);
            }
        }
        pen += glyph.advance * size;
    }
    edges
}

fn fill_text(coverage: &mut [f64], width: u32, height: u32, edges: &[[f64; 4]]) {
    let weight = 1.0 / (SAMPLES * SAMPLES) as f64;
    let mut crossings: Vec<(f64, i32)> = Vec::new();
    for row in 0..height as usize * SAMPLES {
        let y = (row as f64 + 0.5) / SAMPLES as f64;
        crossings.clear();
        for [x0, y0, x1, y1] in edges {
            if (*y0 <= y) != (*y1 <= y) {
                let x = x0 + (y - y0) * (x1 - x0) / (y1 - y0);
                crossings.push((x, if y1 > y0 { 1 } else { -1 }));
            }
        }
        if crossings.is_empty() {
            continue;
        }
        crossings.sort_by(|left, right| left.0.total_cmp(&right.0));
        let (mut next, mut winding) = (0, 0);
        for column in 0..width as usize * SAMPLES {
            let x = (column as f64 + 0.5) / SAMPLES as f64;
            while next < crossings.len() && crossings[next].0 <= x {
                winding += crossings[next].1;
                next += 1;
            }
            if winding != 0 {
                coverage[(row / SAMPLES) * width as usize + column / SAMPLES] += weight;
            }
        }
    }
}

fn capsule(x: f64, y: f64, left: f64, top: f64, width: f64, height: f64) -> bool {
    if width <= 0.0 || y < top || y > top + height || x < left || x > left + width {
        return false;
    }
    let radius = (height / 2.0).min(width / 2.0);
    let nearest = x.clamp(left + radius, left + width - radius);
    (x - nearest).hypot(y - (top + height / 2.0)) <= radius
}

fn fill_meter(
    fill: &mut [f64],
    track: &mut [f64],
    width: u32,
    layout: &Layout,
    index: usize,
    value: Option<f64>,
) {
    let weight = 1.0 / (SAMPLES * SAMPLES) as f64;
    let top = (layout.top + METER_TOP * layout.unit).round();
    let height = (METER_HEIGHT * layout.unit).round().max(2.0);
    let left = layout.left(index);
    let filled = match value {
        Some(value) if value > 0.0 => (value * layout.cell).max(height),
        _ => 0.0,
    };
    for row in top as usize..(top + height) as usize {
        for column in left as usize..(left + layout.cell) as usize {
            let at = row * width as usize + column;
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let x = column as f64 + (sx as f64 + 0.5) / SAMPLES as f64;
                    let y = row as f64 + (sy as f64 + 0.5) / SAMPLES as f64;
                    if !capsule(x, y, left, top, layout.cell, height) {
                        continue;
                    }
                    if capsule(x, y, left, top, filled, height) {
                        fill[at] += weight;
                    } else {
                        track[at] += weight;
                    }
                }
            }
        }
    }
}

fn color(part: Part, cell: Cell, style: IconStyle) -> ([u8; 3], f64) {
    let dim = match (cell.stale, style) {
        (false, _) => 1.0,
        (true, IconStyle::Template) => STALE_ALPHA,
        (true, _) => TASKBAR_STALE_ALPHA,
    };
    let palette = match style {
        IconStyle::Template => {
            let alpha = if part == Part::Track {
                TRACK_ALPHA
            } else {
                1.0
            };
            return ([0, 0, 0], alpha * dim);
        }
        IconStyle::LightTaskbar => &LIGHT,
        IconStyle::DarkTaskbar => &DARK,
    };
    let value = cell.remaining.map(|value| value.clamp(0.0, 100.0) / 100.0);
    let rgb = match (part, value) {
        (Part::Track, _) => palette.track,
        (Part::Fill, Some(value)) if !cell.stale => match tier(value) {
            Tier::Normal => palette.normal,
            Tier::Warn => palette.warn,
            Tier::Critical => palette.critical,
        },
        _ => palette.neutral,
    };
    let alpha = if part == Part::Track && cell.stale {
        1.0
    } else {
        dim
    };
    (rgb, alpha)
}

pub fn width(height: u32, cells: usize, square: bool) -> u32 {
    Layout::new(height, cells, square).width()
}

pub fn raster(height: u32, cells: &[Cell], style: IconStyle, square: bool) -> (u32, Vec<Pixel>) {
    let layout = Layout::new(height, cells.len(), square);
    let width = layout.width();
    let area = (width * height) as usize;
    let mut pixels = vec![
        Pixel {
            coverage: 0.0,
            rgba: [0; 4],
        };
        area
    ];
    let unknown = [Cell {
        remaining: None,
        stale: false,
    }];
    let cells = if cells.is_empty() { &unknown } else { cells };
    for (index, cell) in cells.iter().take(layout.cells.max(1)).enumerate() {
        let value = cell.remaining.map(|value| value.clamp(0.0, 100.0) / 100.0);
        let (mut text, mut fill, mut track) = (vec![0.0; area], vec![0.0; area], vec![0.0; area]);
        fill_text(
            &mut text,
            width,
            height,
            &edges(&layout, index, cell.remaining),
        );
        fill_meter(&mut fill, &mut track, width, &layout, index, value);
        for (at, pixel) in pixels.iter_mut().enumerate() {
            let parts = [
                (Part::Text, text[at]),
                (Part::Fill, fill[at]),
                (Part::Track, track[at]),
            ];
            let (mut alpha, mut channels) = (0.0, [0.0_f64; 3]);
            for (part, coverage) in parts {
                if coverage <= 0.0 {
                    continue;
                }
                let (rgb, weight) = color(part, *cell, style);
                alpha += coverage * weight;
                for (channel, component) in channels.iter_mut().zip(rgb) {
                    *channel += f64::from(component) * coverage * weight;
                }
            }
            if alpha <= 0.0 {
                continue;
            }
            let rgb = channels.map(|channel| (channel / alpha).round() as u8);
            *pixel = Pixel {
                coverage: text[at] + fill[at],
                rgba: [
                    rgb[0],
                    rgb[1],
                    rgb[2],
                    (alpha.min(1.0) * 255.0).round() as u8,
                ],
            };
        }
    }
    (width, pixels)
}

pub fn numbers_rgba(height: u32, cells: &[Cell], style: IconStyle, square: bool) -> (u32, Vec<u8>) {
    let (width, pixels) = raster(height, cells, style, square);
    (
        width,
        pixels.into_iter().flat_map(|pixel| pixel.rgba).collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::super::ring::bars::{cases, composite, contrast, Case};
    use super::*;

    const BAR: u32 = 44;
    const SQUARES: [u32; 4] = [16, 20, 24, 32];
    const STATES: [(&str, Option<f64>, bool); 8] = [
        ("100", Some(100.0), false),
        ("82", Some(82.0), false),
        ("42", Some(42.0), false),
        ("14", Some(14.0), false),
        ("3", Some(3.0), false),
        ("under-1", Some(0.4), false),
        ("unknown", None, false),
        ("stale", Some(42.0), true),
    ];

    fn one(remaining: Option<f64>, stale: bool) -> [Cell; 1] {
        [Cell { remaining, stale }]
    }

    fn alphas(height: u32, cells: &[Cell], square: bool) -> (u32, Vec<u8>) {
        let (width, bytes) = numbers_rgba(height, cells, IconStyle::Template, square);
        (width, bytes.chunks(4).map(|pixel| pixel[3]).collect())
    }

    fn min_contrast(case: &Case, height: u32, cell: Cell, square: bool) -> f64 {
        let background = case.background.map(f64::from);
        raster(height, &[cell], case.style, square)
            .1
            .iter()
            .filter(|pixel| pixel.coverage >= 1.0)
            .map(|pixel| {
                contrast(
                    composite(pixel.rgba, case.tint, case.background),
                    background,
                )
            })
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn labels_floor_and_mark_under_one_percent() {
        assert_eq!(label(100.0), "100");
        assert_eq!(label(42.9), "42");
        assert_eq!(label(0.4), "<1");
        assert_eq!(label(0.0), "0");
    }

    #[test]
    fn the_bar_image_grows_by_one_cell_per_account_up_to_the_cap() {
        assert_eq!(width(BAR, 1, false), 42);
        assert_eq!(width(BAR, 2, false), 42 + 14 + 42);
        assert_eq!(width(BAR, 0, false), width(BAR, 1, false));
        assert_eq!(width(BAR, 9, false), width(BAR, MAX_CELLS, false));
        let two = [
            Cell {
                remaining: Some(42.0),
                stale: false,
            },
            Cell {
                remaining: Some(87.0),
                stale: false,
            },
        ];
        let (wide, bytes) = numbers_rgba(BAR, &two, IconStyle::Template, false);
        assert_eq!(bytes.len(), (wide * BAR * 4) as usize);
        let column = |x: u32| (0..BAR).any(|y| bytes[((y * wide + x) * 4 + 3) as usize] > 0);
        assert!((0..42).any(column) && (56..98).any(column));
        assert!(!(42..56).any(column), "the gap between accounts is empty");
    }

    #[test]
    fn a_taskbar_square_holds_one_number() {
        for size in SQUARES {
            let two = [
                Cell {
                    remaining: Some(42.0),
                    stale: false,
                },
                Cell {
                    remaining: Some(87.0),
                    stale: false,
                },
            ];
            assert_eq!(width(size, 2, true), size);
            assert_eq!(
                numbers_rgba(size, &two, IconStyle::DarkTaskbar, true),
                numbers_rgba(size, &two[..1], IconStyle::DarkTaskbar, true)
            );
        }
    }

    #[test]
    fn every_state_reads_on_light_and_dark_bars() {
        for case in cases() {
            for (height, square) in SQUARES
                .into_iter()
                .map(|size| (size, true))
                .chain([(BAR, false)])
            {
                for (name, remaining, stale) in STATES {
                    let min = min_contrast(&case, height, Cell { remaining, stale }, square);
                    assert!(
                        min.is_finite(),
                        "{} {height} {name} has no solid pixels",
                        case.name
                    );
                    assert!(
                        min >= 3.0,
                        "{} {height} {name} contrast {min:.2}",
                        case.name
                    );
                }
            }
        }
    }

    #[test]
    fn template_varies_only_alpha() {
        for (_, remaining, stale) in STATES {
            let (_, bytes) = numbers_rgba(BAR, &one(remaining, stale), IconStyle::Template, false);
            assert!(bytes.chunks(4).all(|pixel| pixel[..3] == [0, 0, 0]));
            assert!(bytes.chunks(4).any(|pixel| pixel[3] > 0 && pixel[3] < 255));
        }
    }

    #[test]
    fn every_whole_percent_draws_a_different_image() {
        for (height, square) in [(BAR, false), (16, true), (32, true)] {
            let mut seen = std::collections::HashSet::new();
            for percent in 0..=100 {
                let image = alphas(height, &one(Some(f64::from(percent)), false), square).1;
                assert!(seen.insert(image), "{percent}% repeats at {height}px");
            }
            assert!(seen.insert(alphas(height, &one(Some(0.4), false), square).1));
            assert!(seen.insert(alphas(height, &one(None, false), square).1));
        }
    }

    #[test]
    fn the_meter_fills_with_what_is_left_and_stays_in_its_rows() {
        let solid = |remaining: Option<f64>| {
            let (width, alpha) = alphas(BAR, &one(remaining, false), false);
            (32..36)
                .flat_map(|y| (0..width).map(move |x| (y * width + x) as usize))
                .filter(|at| alpha[*at] == 255)
                .count()
        };
        assert_eq!(solid(None), 0);
        assert_eq!(solid(Some(0.0)), 0);
        let mut last = 0;
        for percent in [1.0, 10.0, 25.0, 50.0, 75.0, 100.0] {
            let now = solid(Some(percent));
            assert!(now > last, "{percent}% fills no more than the step before");
            last = now;
        }
        let (width, alpha) = alphas(BAR, &one(Some(100.0), false), false);
        let rows = |range: std::ops::Range<u32>| {
            range
                .flat_map(|y| (0..width).map(move |x| (y * width + x) as usize))
                .any(|at| alpha[at] > 0)
        };
        assert!(!rows(0..6), "nothing above the digits");
        assert!(!rows(28..32), "a clear line between digits and meter");
        assert!(!rows(36..44), "nothing below the meter");
    }

    #[test]
    fn a_last_known_reading_is_dimmed() {
        let fresh = alphas(BAR, &one(Some(42.0), false), false).1;
        let stale = alphas(BAR, &one(Some(42.0), true), false).1;
        assert_eq!(fresh.iter().max(), Some(&255));
        assert_eq!(stale.iter().max(), Some(&140));
        assert_eq!(
            fresh.iter().filter(|alpha| **alpha > 0).count(),
            stale.iter().filter(|alpha| **alpha > 0).count()
        );
    }

    #[test]
    fn taskbar_colour_follows_what_is_left() {
        let fill = |remaining: f64, stale: bool| {
            let (width, pixels) = raster(
                32,
                &one(Some(remaining), stale),
                IconStyle::DarkTaskbar,
                true,
            );
            let at = (27 * width + 1) as usize;
            [pixels[at].rgba[0], pixels[at].rgba[1], pixels[at].rgba[2]]
        };
        assert_eq!(fill(60.0, false), DARK.normal);
        assert_eq!(fill(15.0, false), DARK.warn);
        assert_eq!(fill(4.0, false), DARK.critical);
        assert_eq!(fill(60.0, true), DARK.neutral);
    }

    #[test]
    #[ignore = "writes docs/images/tray previews"]
    fn write_previews() {
        let directory =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/images/tray");
        std::fs::create_dir_all(&directory).unwrap();
        let pairs: Vec<[Cell; 2]> = [(82.0, 64.0), (42.0, 87.0), (14.0, 100.0), (0.4, 3.0)]
            .into_iter()
            .map(|(left, right)| {
                [
                    Cell {
                        remaining: Some(left),
                        stale: false,
                    },
                    Cell {
                        remaining: Some(right),
                        stale: false,
                    },
                ]
            })
            .collect();
        let mut rows: Vec<(u32, bool, Vec<Cell>)> = Vec::new();
        for (_, remaining, stale) in STATES {
            rows.push((BAR, false, vec![Cell { remaining, stale }]));
        }
        for pair in &pairs {
            rows.push((BAR, false, pair.to_vec()));
        }
        rows.push((
            BAR,
            false,
            vec![
                Cell {
                    remaining: Some(42.0),
                    stale: true,
                },
                Cell {
                    remaining: None,
                    stale: false,
                },
            ],
        ));
        for size in SQUARES {
            for (_, remaining, stale) in STATES {
                rows.push((size, true, vec![Cell { remaining, stale }]));
            }
        }
        let (cell_width, cell_height, columns) = (120_u32, 56_u32, 8_u32);
        let lines = [true, false]
            .into_iter()
            .map(|squares| {
                rows.iter()
                    .filter(|(_, square, _)| *square == squares)
                    .count()
            })
            .max()
            .map_or(1, |count| (count as u32).div_ceil(columns));
        let width = cell_width * columns;
        let height = cell_height * lines * cases().len() as u32;
        let mut sheet = vec![0_u8; (width * height * 3) as usize];
        for (band, case) in cases().iter().enumerate() {
            let squares = case.tint.is_none();
            for y in 0..cell_height * lines {
                for x in 0..width {
                    let offset =
                        (((band as u32 * cell_height * lines + y) * width + x) * 3) as usize;
                    sheet[offset..offset + 3].copy_from_slice(&case.background);
                }
            }
            let shown = rows.iter().filter(|(_, square, _)| *square == squares);
            for (index, (size, square, cells)) in shown.enumerate() {
                let (image_width, pixels) = raster(*size, cells, case.style, *square);
                let top = band as u32 * cell_height * lines
                    + (index as u32 / columns) * cell_height
                    + (cell_height - size) / 2;
                let left = (index as u32 % columns) * cell_width + (cell_width - image_width) / 2;
                for y in 0..*size {
                    for x in 0..image_width {
                        let pixel = &pixels[(y * image_width + x) as usize];
                        let rgb = composite(pixel.rgba, case.tint, case.background);
                        let offset = (((top + y) * width + left + x) * 3) as usize;
                        for (i, channel) in rgb.into_iter().enumerate() {
                            sheet[offset + i] = channel.round() as u8;
                        }
                    }
                }
            }
        }
        let zoom = 3;
        let mut zoomed = vec![0_u8; (width * height * 3 * zoom * zoom) as usize];
        for y in 0..height * zoom {
            for x in 0..width * zoom {
                let source = (((y / zoom) * width + x / zoom) * 3) as usize;
                let target = ((y * width * zoom + x) * 3) as usize;
                zoomed[target..target + 3].copy_from_slice(&sheet[source..source + 3]);
            }
        }
        for (name, bytes, scale) in [
            ("numbers-sheet.png", &sheet, 1),
            ("numbers-sheet@3x.png", &zoomed, zoom),
        ] {
            let file = std::fs::File::create(directory.join(name)).unwrap();
            let mut encoder = png::Encoder::new(file, width * scale, height * scale);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            encoder
                .write_header()
                .unwrap()
                .write_image_data(bytes)
                .unwrap();
        }
    }
}
