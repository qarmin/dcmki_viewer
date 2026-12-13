// Layout constants and coordinate mapping.

// Each diagram panel: square DIAG_SZ x DIAG_SZ (the drawable field area).
// Plus a TITLE_H header strip, so total panel height = DIAG_SZ + TITLE_H.
pub const DIAG_SZ: f32 = 510.0;
pub const TITLE_H: f32 = 26.0;
/// Gap between the outer edge of the outermost cell and the panel border.
pub const MAR: f32 = 6.0;

pub const GAP: f32 = 10.0;
pub const HEADER_H: f32 = 70.0;
pub const STATS_W: f32 = 320.0;

// Overall SVG width
pub const SVG_W: u32 = (GAP + DIAG_SZ + GAP + DIAG_SZ + GAP + STATS_W + GAP) as u32;
/// Narrower width for suprathreshold (no grayscale column).
pub const SVG_W_SUPRA: u32 = (GAP + DIAG_SZ + GAP + STATS_W + GAP) as u32;

/// Compute SVG height for a given number of diagram rows.
pub const fn svg_h(rows: u32) -> u32 {
    let panel_h = DIAG_SZ + TITLE_H;
    (HEADER_H + GAP + rows as f32 * panel_h + (rows - 1) as f32 * GAP + GAP) as u32
}

/// Degrees between adjacent test points for a given field extent.
fn deg_step(extent: f32) -> f32 {
    if extent <= 12.0 { 2.0 } else { 6.0 }
}

/// Pixel distance between the outermost test point centers.
/// Sized so that a full cell fits on each side without touching the panel border.
fn center_span(extent: f32) -> f32 {
    (DIAG_SZ - 2.0 * MAR) / (1.0 + deg_step(extent) / (2.0 * extent))
}

/// Distance from the panel edge to the outermost test point center.
pub fn diag_margin(extent: f32) -> f32 {
    (DIAG_SZ - center_span(extent)) / 2.0
}

/// Map visual field coordinates (degrees) to SVG pixel coordinates inside
/// a square diagram area at (`panel_x`, `inner_py`) with side length `DIAG_SZ`.
///
/// VF convention: +x = right, +y = up.
/// SVG convention: +x = right, +y = down.
pub fn vf_to_px(vx: f32, vy: f32, panel_x: f32, inner_py: f32, extent: f32) -> (f32, f32) {
    let span = center_span(extent);
    let mar = (DIAG_SZ - span) / 2.0;
    let px = panel_x + mar + (vx + extent) / (2.0 * extent) * span;
    let py = inner_py + mar + (extent - vy) / (2.0 * extent) * span;
    (px, py)
}

/// Half-width of one cell (point) in SVG pixels - adjacent cells just touch.
pub fn cell_radius(extent: f32) -> f32 {
    deg_step(extent) * center_span(extent) / (2.0 * extent) * 0.5
}
