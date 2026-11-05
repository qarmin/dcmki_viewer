use std::collections::HashMap;

use crate::visual_field::data::VfPoint;
use crate::visual_field::patterns::tone_for_db;

/// Tiles per test-point spacing along each axis.
const TILES_PER_STEP: i32 = 3;

pub struct Tile {
    /// Tile index along each axis, counted from the meridian (never 0): 1, 2, ... or -1, -2, ...
    pub kx: i32,
    pub ky: i32,
    pub tone: usize,
}

pub struct Grayscale {
    pub tiles: Vec<Tile>,
    /// Drawn tile spacing in degrees; tile `k` is centered at `k * pitch_deg`.
    pub pitch_deg: f32,
}

/// Test points on a regular lattice `(i + 0.5) * step`, with gaps filled from lattice neighbours.
struct Lattice {
    step: f32,
    values: HashMap<(i32, i32), f32>,
    i_range: (i32, i32),
    j_range: (i32, i32),
}

impl Lattice {
    fn new(points: &[VfPoint]) -> Option<Self> {
        let step = lattice_step(points)?;
        let index = |c: f32| -> Option<i32> {
            let i = c / step - 0.5;
            ((i - i.round()).abs() < 0.05).then_some(i.round() as i32)
        };
        let values: HashMap<(i32, i32), f32> = points
            .iter()
            .filter_map(|p| {
                let db = if p.seen { p.sensitivity? } else { 0.0 };
                Some(((index(p.x)?, index(p.y)?), db))
            })
            .collect();
        let range = |f: fn(&(i32, i32)) -> i32| {
            let it = values.keys().map(f);
            (it.clone().min().unwrap_or(0), it.max().unwrap_or(0))
        };
        let i_range = range(|k| k.0);
        let j_range = range(|k| k.1);
        let mut lattice = Self {
            step,
            values,
            i_range,
            j_range,
        };
        if lattice.values.is_empty() {
            return None;
        }
        lattice.fill_gaps();
        Some(lattice)
    }

    fn fill_gaps(&mut self) {
        loop {
            let mut filled = Vec::new();
            for i in self.i_range.0..=self.i_range.1 {
                for j in self.j_range.0..=self.j_range.1 {
                    if self.values.contains_key(&(i, j)) {
                        continue;
                    }
                    let neighbours: Vec<f32> = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .filter_map(|(di, dj)| self.values.get(&(i + di, j + dj)).copied())
                        .collect();
                    if !neighbours.is_empty() {
                        filled.push(((i, j), neighbours.iter().sum::<f32>() / neighbours.len() as f32));
                    }
                }
            }
            if filled.is_empty() {
                return;
            }
            self.values.extend(filled);
        }
    }

    /// Bilinear interpolation at a position given in test-point spacings from fixation; points
    /// closer to a meridian than the first test row take that row's value instead of crossing it.
    fn sample(&self, x: f32, y: f32) -> f32 {
        let axis = |c: f32, (lo, hi): (i32, i32)| -> (i32, f32) {
            let u = (if c > 0.0 { c.max(0.5) } else { c.min(-0.5) } - 0.5).clamp(lo as f32, hi as f32);
            let base = (u.floor() as i32).clamp(lo, (hi - 1).max(lo));
            (base, (u - base as f32).clamp(0.0, 1.0))
        };
        let (i, tx) = axis(x, self.i_range);
        let (j, ty) = axis(y, self.j_range);
        let at = |di: i32, dj: i32| self.values.get(&(i + di, j + dj)).copied().unwrap_or(0.0);
        let bottom = at(0, 0) * (1.0 - tx) + at(1, 0) * tx;
        let top = at(0, 1) * (1.0 - tx) + at(1, 1) * tx;
        bottom * (1.0 - ty) + top * ty
    }
}

/// Smallest spacing between distinct test point coordinates, e.g. 6 for 24-2/30-2 and 2 for 10-2.
fn lattice_step(points: &[VfPoint]) -> Option<f32> {
    let mut coords: Vec<f32> = points.iter().flat_map(|p| [p.x, p.y]).collect();
    coords.sort_by(f32::total_cmp);
    coords.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    coords
        .windows(2)
        .map(|w| w[1] - w[0])
        .filter(|d| *d > 0.5)
        .min_by(f32::total_cmp)
}

/// HFA-style grayscale: threshold values interpolated on a grid three times denser than the test
/// pattern and quantised into 5 dB tones, inside a circle reaching just past the outermost points.
pub fn build(points: &[VfPoint]) -> Option<Grayscale> {
    let lattice = Lattice::new(points)?;
    let max_index = [
        lattice.i_range.0,
        lattice.i_range.1,
        lattice.j_range.0,
        lattice.j_range.1,
    ]
    .into_iter()
    .map(|i| if i < 0 { -i } else { i + 1 })
    .max()?;
    let tiles_per_half = max_index * TILES_PER_STEP - 1;
    let tile_center = |k: i32| (2 * k.abs() - 1) as f32 * k.signum() as f32 / (2 * TILES_PER_STEP) as f32;
    let radius = max_index as f32 - 0.5 + 1.0 / TILES_PER_STEP as f32;

    let ks: Vec<i32> = (-tiles_per_half..=tiles_per_half).filter(|k| *k != 0).collect();
    let tiles = ks
        .iter()
        .flat_map(|&kx| ks.iter().map(move |&ky| (kx, ky)))
        .filter(|&(kx, ky)| tile_center(kx).hypot(tile_center(ky)) <= radius)
        .map(|(kx, ky)| {
            let db = lattice.sample(tile_center(kx), tile_center(ky));
            Tile {
                kx,
                ky,
                tone: tone_for_db(db),
            }
        })
        .collect();

    let half_width_deg = max_index as f32 * lattice.step;
    Some(Grayscale {
        tiles,
        pitch_deg: half_width_deg / (tiles_per_half as f32 + 0.5),
    })
}
