use crate::visual_field::{
    data::{DicomVfData, TestStrategy, VfPoint},
    grayscale,
    layout::{DIAG_SZ, HEADER_H, TITLE_H, cell_radius, diag_margin, vf_to_px},
    patterns::{Significance, TONES, bitmap_path_element, push_bitmap_path},
    svg_helpers::{circle_outline, group_clip, line, rect, triangle_outline, txt},
};

const MARKER_RADIUS_PER_FONT: f32 = 0.4;
const MARKER_STROKE: f32 = 1.2;

#[derive(Clone, Copy)]
enum SupraStatus {
    NoDefect,       // circle, white  — seen at normal sensitivity
    RelativeDefect, // X  gray   — seen only at max stimulus (sensitivity ≈ 0)
    PossibleDefect, // square, dark   — not seen, TwoZone (can't rule out absolute)
    AbsoluteDefect, // square, black  — not seen, ThreeZone / QuantifyDefects
}

fn classify_suprathreshold(pt: &VfPoint, strategy: TestStrategy) -> SupraStatus {
    if !pt.seen {
        if strategy == TestStrategy::TwoZone {
            SupraStatus::PossibleDefect
        } else {
            SupraStatus::AbsoluteDefect
        }
    } else if pt.sensitivity.is_some_and(|s| s.abs() < 0.5) {
        // sensitivity == 0 dB: seen at maximum stimulus → relative defect
        SupraStatus::RelativeDefect
    } else {
        SupraStatus::NoDefect
    }
}

/// Draw a suprathreshold point in the threshold panel.
/// Returns SVG for the symbol: circle and triangle outlines, X as text, solid rect for black squares.
fn supra_threshold_cell(ppx: f32, ppy: f32, cr: f32, fs: f32, status: SupraStatus, is_blind_spot: bool) -> String {
    if is_blind_spot {
        return triangle_outline(ppx, ppy, fs * MARKER_RADIUS_PER_FONT, TEXT_DIM, MARKER_STROKE);
    }
    match status {
        SupraStatus::NoDefect => circle_outline(ppx, ppy, fs * MARKER_RADIUS_PER_FONT, TEXT_PRIMARY, MARKER_STROKE),
        SupraStatus::RelativeDefect => txt(ppx, ppy, "X", ORANGE, fs, "middle", "bold"),
        SupraStatus::PossibleDefect => rect(ppx - cr * 0.7, ppy - cr * 0.7, cr * 1.4, cr * 1.4, "#555555", 0.0),
        SupraStatus::AbsoluteDefect => rect(ppx - cr * 0.7, ppy - cr * 0.7, cr * 1.4, cr * 1.4, "#000000", 0.0),
    }
}

// Color palette
pub const BG: &str = "#1a1b26";
pub const PANEL_BG: &str = "#24283b";
pub const PANEL_TITLE_BG: &str = "#1e2235";
pub const HEADER_BG: &str = "#16213e";
pub const BORDER: &str = "#7aa2f7";
pub const TEXT_PRIMARY: &str = "#c0caf5";
pub const TEXT_DIM: &str = "#565f89";
pub const TEXT_LABEL: &str = "#7aa2f7";
pub const GREEN: &str = "#9ece6a";
pub const RED: &str = "#f7768e";
pub const ORANGE: &str = "#e0af68";
pub const CYAN: &str = "#7dcfff";
const PAPER: &str = "#ffffff";
const INK: &str = "#000000";

/// Pattern deviation plots are replaced by a note when MD is worse than this (dB), as on HFA printouts.
const PD_MD_LIMIT: f32 = -20.0;
/// Probability symbol edge relative to the test point spacing.
const PROB_SYMBOL_SCALE: f32 = 0.62;

pub fn draw_header(data: &DicomVfData, svg_w: f32) -> String {
    let mut s = String::new();
    s.push_str(&rect(0.0, 0.0, svg_w, HEADER_H, HEADER_BG, 0.0));
    s.push_str(&txt(16.0, 27.0, "Visual Field Analysis", CYAN, 19.0, "start", "bold"));

    // Second line: device info + series description
    let mut sub_parts: Vec<&str> = Vec::new();
    let device_label = match (&data.manufacturer, &data.model_name) {
        (Some(m), Some(model)) => {
            let l = format!("{m} {model}");
            sub_parts.push("");
            l
        }
        (Some(m), None) => {
            sub_parts.push("");
            m.clone()
        }
        (None, Some(model)) => {
            sub_parts.push("");
            model.clone()
        }
        _ => String::new(),
    };
    // Fix up: replace placeholder with actual ref
    if !device_label.is_empty() {
        sub_parts.clear();
        sub_parts.push(&device_label);
    }
    if let Some(desc) = &data.series_description {
        sub_parts.push(desc);
    }
    let sub_line = sub_parts.join(" | ");
    if sub_line.is_empty() {
        s.push_str(&txt(
            16.0,
            52.0,
            "Ophthalmic Perimetry",
            TEXT_LABEL,
            12.5,
            "start",
            "normal",
        ));
    } else {
        s.push_str(&txt(16.0, 52.0, &sub_line, TEXT_LABEL, 12.5, "start", "normal"));
    }

    // Center: patient name + demographics
    let mut name_line = data.patient_name.clone();
    let mut demo_parts: Vec<String> = Vec::new();
    if let Some(age) = &data.patient_age {
        demo_parts.push(format!("Age: {age}"));
    }
    if let Some(sex) = &data.patient_sex {
        demo_parts.push(sex.clone());
    }
    if !demo_parts.is_empty() {
        name_line = format!("{} ({})", name_line, demo_parts.join(", "));
    }
    s.push_str(&txt(
        svg_w / 2.0,
        27.0,
        &name_line,
        TEXT_PRIMARY,
        19.0,
        "middle",
        "bold",
    ));

    // Date + DOB
    let mut date_parts: Vec<String> = Vec::new();
    if !data.study_date.is_empty() {
        date_parts.push(format!("Study: {}", data.study_date));
    }
    if let Some(dob) = &data.patient_birth_date {
        date_parts.push(format!("DOB: {dob}"));
    }
    if !date_parts.is_empty() {
        s.push_str(&txt(
            svg_w / 2.0,
            52.0,
            &date_parts.join("  |  "),
            TEXT_DIM,
            12.5,
            "middle",
            "normal",
        ));
    }

    let lat = data.laterality.to_uppercase();
    let eye_label = match lat.as_str() {
        "R" | "RIGHT" | "OD" => "OD  Right Eye",
        "L" | "LEFT" | "OS" => "OS  Left Eye",
        other if !other.is_empty() => other,
        _ => "",
    };
    if !eye_label.is_empty() {
        let bx = svg_w - 170.0;
        let bc = if eye_label.contains("Right") {
            "#1a3a8a"
        } else {
            "#8a2a1a"
        };
        s.push_str(&rect(bx, 16.0, 160.0, 38.0, bc, 6.0));
        s.push_str(&txt(bx + 80.0, 35.0, eye_label, "#ffffff", 13.5, "middle", "bold"));
    }

    s.push_str(&line(0.0, HEADER_H, svg_w, HEADER_H, BORDER, 0.8));
    s
}

// Shared: draw grid (crosshair + ticks) inside the diagram area
fn draw_grid(extent: f32, px: f32, inner_py: f32, color: &str) -> String {
    let mar = diag_margin(extent);
    let (cx, cy) = vf_to_px(0.0, 0.0, px, inner_py, extent);
    let mut s = String::new();

    // Center crosshair
    s.push_str(&line(px + mar, cy, px + DIAG_SZ - mar, cy, color, 0.7));
    s.push_str(&line(cx, inner_py + mar, cx, inner_py + DIAG_SZ - mar, color, 0.7));

    // Tick marks every 10 degrees
    let ticks: &[f32] = if extent <= 12.0 {
        &[-10.0, -5.0, 5.0, 10.0]
    } else {
        &[-30.0, -20.0, -10.0, 10.0, 20.0, 30.0]
    };
    for &deg in ticks.iter().filter(|d| d.abs() <= extent) {
        let (tx, _) = vf_to_px(deg, 0.0, px, inner_py, extent);
        s.push_str(&line(tx, cy - 5.0, tx, cy + 5.0, color, 0.5));
        let (_, ty) = vf_to_px(0.0, deg, px, inner_py, extent);
        s.push_str(&line(cx - 5.0, ty, cx + 5.0, ty, color, 0.5));
    }
    s
}

fn panel_title(px: f32, py: f32, label: &str) -> String {
    let mut s = rect(px, py, DIAG_SZ, TITLE_H, PANEL_TITLE_BG, 4.0);
    s.push_str(&txt(
        px + DIAG_SZ / 2.0,
        py + TITLE_H / 2.0,
        label,
        TEXT_LABEL,
        14.0,
        "middle",
        "bold",
    ));
    s
}

// Helper: total panel height = DIAG_SZ (diagram) + TITLE_H (header strip)
pub fn panel_h() -> f32 {
    DIAG_SZ + TITLE_H
}

// Panel 1: Threshold (dB) - plain numbers for threshold exams, symbols for suprathreshold.
pub fn draw_threshold(data: &DicomVfData, px: f32, py: f32, clip_id: &str) -> String {
    let extent = data.horizontal_extent;
    let inner_py = py + TITLE_H;
    let cr = cell_radius(extent);
    let fs = (cr * 0.95).clamp(10.0, 26.0);

    let mut body = String::new();
    body.push_str(&rect(px, inner_py, DIAG_SZ, DIAG_SZ, PANEL_BG, 0.0));
    body.push_str(&draw_grid(extent, px, inner_py, TEXT_DIM));

    if data.test_strategy.is_suprathreshold() {
        for pt in &data.points {
            let (ppx, ppy) = vf_to_px(pt.x, pt.y, px, inner_py, extent);
            let status = classify_suprathreshold(pt, data.test_strategy);
            body.push_str(&supra_threshold_cell(ppx, ppy, cr, fs, status, pt.is_blind_spot));
        }
    } else {
        for pt in &data.points {
            let (ppx, ppy) = vf_to_px(pt.x, pt.y, px, inner_py, extent);
            if pt.is_blind_spot {
                body.push_str(&triangle_outline(
                    ppx,
                    ppy,
                    fs * MARKER_RADIUS_PER_FONT,
                    TEXT_DIM,
                    MARKER_STROKE,
                ));
            } else if !pt.seen {
                body.push_str(&txt(ppx, ppy, "<0", RED, fs, "middle", "bold"));
            } else if let Some(s) = pt.sensitivity {
                body.push_str(&txt(ppx, ppy, &format!("{s:.0}"), TEXT_PRIMARY, fs, "middle", "normal"));
            }
        }
    }

    let mut s = rect(px, py, DIAG_SZ, panel_h(), PANEL_BG, 4.0);
    s.push_str(&panel_title(px, py, "Threshold (dB)"));
    s.push_str(&group_clip(clip_id, &body));
    s
}

// Panel 2: HFA-style grayscale - dithered 5 dB tones interpolated between test points (threshold only).
pub fn draw_grayscale(data: &DicomVfData, px: f32, py: f32, clip_id: &str) -> String {
    let extent = data.horizontal_extent;
    let inner_py = py + TITLE_H;

    let mut body = rect(px, inner_py, DIAG_SZ, DIAG_SZ, PAPER, 0.0);
    if let Some(gs) = grayscale::build(&data.points) {
        let (cx, cy) = vf_to_px(0.0, 0.0, px, inner_py, extent);
        let pitch = vf_to_px(gs.pitch_deg, 0.0, px, inner_py, extent).0 - cx;
        let mut d = String::new();
        for tile in &gs.tiles {
            let tx = cx + tile.kx as f32 * pitch - pitch / 2.0;
            let ty = cy - tile.ky as f32 * pitch - pitch / 2.0;
            push_bitmap_path(&mut d, TONES[tile.tone], tx, ty, pitch);
        }
        body.push_str(&bitmap_path_element(&d));
    }
    body.push_str(&draw_grid(extent, px, inner_py, INK));

    let mut s = rect(px, py, DIAG_SZ, panel_h(), PANEL_BG, 4.0);
    s.push_str(&panel_title(px, py, "Grayscale"));
    s.push_str(&group_clip(clip_id, &body));
    s
}

fn pd_suppressed(data: &DicomVfData) -> bool {
    data.md.is_some_and(|md| md < PD_MD_LIMIT)
}

fn centered_message(px: f32, inner_py: f32, lines: &[&str]) -> String {
    let top = inner_py + DIAG_SZ / 2.0 - (lines.len() as f32 - 1.0) * 11.0;
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            txt(
                px + DIAG_SZ / 2.0,
                top + i as f32 * 22.0,
                l,
                TEXT_DIM,
                16.0,
                "middle",
                "normal",
            )
        })
        .collect()
}

fn draw_deviation_values(
    data: &DicomVfData,
    px: f32,
    py: f32,
    clip_id: &str,
    title: &str,
    value: fn(&VfPoint) -> Option<f32>,
) -> String {
    let extent = data.horizontal_extent;
    let inner_py = py + TITLE_H;
    let cr = cell_radius(extent);
    let fs = (cr * 0.80).clamp(9.0, 21.0);

    let mut body = rect(px, inner_py, DIAG_SZ, DIAG_SZ, PANEL_BG, 0.0);
    if data.points.iter().any(|p| value(p).is_some()) {
        body.push_str(&draw_grid(extent, px, inner_py, TEXT_DIM));
        for pt in data.points.iter().filter(|p| !p.hidden_in_deviation) {
            if let Some(dev) = value(pt) {
                let (ppx, ppy) = vf_to_px(pt.x, pt.y, px, inner_py, extent);
                let col = if dev < -4.0 {
                    RED
                } else if dev < -2.0 {
                    ORANGE
                } else {
                    GREEN
                };
                body.push_str(&txt(ppx, ppy, &format!("{dev:+.0}"), col, fs, "middle", "bold"));
            }
        }
    } else {
        body.push_str(&centered_message(px, inner_py, &["No data"]));
    }

    let mut s = rect(px, py, DIAG_SZ, panel_h(), PANEL_BG, 4.0);
    s.push_str(&panel_title(px, py, title));
    s.push_str(&group_clip(clip_id, &body));
    s
}

// Panel 3: Total Deviation (dB) - signed numbers, color coded
pub fn draw_td(data: &DicomVfData, px: f32, py: f32, clip_id: &str) -> String {
    draw_deviation_values(data, px, py, clip_id, "Total Deviation (dB)", |p| p.td)
}

// Panel 4: Pattern Deviation (dB) - signed numbers, color coded
pub fn draw_pd(data: &DicomVfData, px: f32, py: f32, clip_id: &str) -> String {
    if pd_suppressed(data) {
        return draw_pd_suppressed(px, py, clip_id, "Pattern Deviation (dB)");
    }
    draw_deviation_values(data, px, py, clip_id, "Pattern Deviation (dB)", |p| p.pd)
}

fn draw_pd_suppressed(px: f32, py: f32, clip_id: &str, title: &str) -> String {
    let inner_py = py + TITLE_H;
    let mut body = rect(px, inner_py, DIAG_SZ, DIAG_SZ, PANEL_BG, 0.0);
    body.push_str(&centered_message(
        px,
        inner_py,
        &["MD worse than -20 dB.", "See the Total Deviation plot."],
    ));
    let mut s = rect(px, py, DIAG_SZ, panel_h(), PANEL_BG, 4.0);
    s.push_str(&panel_title(px, py, title));
    s.push_str(&group_clip(clip_id, &body));
    s
}

// Probability plots - HFA dither symbols at each test point (dot = normal, black = p < 0.5%)
fn draw_prob(
    data: &DicomVfData,
    px: f32,
    py: f32,
    clip_id: &str,
    title: &str,
    probability: fn(&VfPoint) -> Option<f32>,
) -> String {
    let extent = data.horizontal_extent;
    let inner_py = py + TITLE_H;
    let size = cell_radius(extent) * 2.0 * PROB_SYMBOL_SCALE;

    let mut body = rect(px, inner_py, DIAG_SZ, DIAG_SZ, PAPER, 0.0);
    body.push_str(&draw_grid(extent, px, inner_py, INK));
    let mut d = String::new();
    for pt in data.points.iter().filter(|p| !p.hidden_in_deviation) {
        if let Some(p) = probability(pt) {
            let (ppx, ppy) = vf_to_px(pt.x, pt.y, px, inner_py, extent);
            let bitmap = Significance::from_percent(p).bitmap();
            push_bitmap_path(&mut d, bitmap, ppx - size / 2.0, ppy - size / 2.0, size);
        }
    }
    body.push_str(&bitmap_path_element(&d));

    let mut s = rect(px, py, DIAG_SZ, panel_h(), PANEL_BG, 4.0);
    s.push_str(&panel_title(px, py, title));
    s.push_str(&group_clip(clip_id, &body));
    s
}

// Panel 5: TD Probability
pub fn draw_td_prob(data: &DicomVfData, px: f32, py: f32, clip_id: &str) -> String {
    draw_prob(data, px, py, clip_id, "TD Probability", |p| p.td_p)
}

// Panel 6: PD Probability
pub fn draw_pd_prob(data: &DicomVfData, px: f32, py: f32, clip_id: &str) -> String {
    if pd_suppressed(data) {
        return draw_pd_suppressed(px, py, clip_id, "PD Probability");
    }
    draw_prob(data, px, py, clip_id, "PD Probability", |p| p.pd_p)
}

// Statistics panel (right column, spans all 3 rows)
#[expect(
    clippy::allow_attributes,
    reason = "row! macro increments ry; last invocation unused"
)]
#[allow(unused_assignments)]
pub fn draw_stats(data: &DicomVfData, px: f32, py: f32, stats_w: f32, stats_h: f32) -> String {
    let mut s = rect(px, py, stats_w, stats_h, PANEL_BG, 4.0);
    s.push_str(&rect(px, py, stats_w, TITLE_H, PANEL_TITLE_BG, 4.0));
    s.push_str(&txt(
        px + stats_w / 2.0,
        py + TITLE_H / 2.0,
        "Statistics",
        TEXT_LABEL,
        14.0,
        "middle",
        "bold",
    ));

    let mut ry = py + TITLE_H + 22.0;
    let lh = 27.0;

    macro_rules! row {
        ($label:expr, $val:expr, $col:expr) => {{
            s.push_str(&line(px + 6.0, ry - 13.0, px + stats_w - 6.0, ry - 13.0, TEXT_DIM, 0.3));
            s.push_str(&txt(px + 10.0, ry, $label, TEXT_DIM, 13.0, "start", "normal"));
            s.push_str(&txt(px + stats_w - 10.0, ry, $val, $col, 13.0, "end", "bold"));
            ry += lh;
        }};
    }

    let md_s = data.md.map_or_else(|| "N/A".to_string(), |v| format!("{v:+.2} dB"));
    let md_c = match data.md {
        Some(v) if v < -3.0 => RED,
        Some(v) if v < -1.0 => ORANGE,
        Some(_) => GREEN,
        None => TEXT_DIM,
    };
    row!("MD", &md_s, md_c);

    let psd_s = data.psd.map_or_else(|| "N/A".to_string(), |v| format!("{v:.2} dB"));
    let psd_c = match data.psd {
        Some(v) if v > 4.0 => RED,
        Some(v) if v > 2.0 => ORANGE,
        Some(_) => GREEN,
        None => TEXT_DIM,
    };
    row!("PSD", &psd_s, psd_c);

    if let Some(ms) = data.mean_sensitivity {
        row!("MS", &format!("{ms:.1} dB"), TEXT_PRIMARY);
    }

    if let Some(f) = data.foveal_sensitivity {
        row!("Fovea", &format!("{f:.0} dB"), TEXT_PRIMARY);
    }

    if let Some(dur) = data.test_duration_s {
        let dur_s = format!("{}:{:02}", dur as u32 / 60, dur as u32 % 60);
        row!("Duration", &dur_s, TEXT_PRIMARY);
    }

    // Test parameters section
    let has_test_params =
        data.stimulus_size.is_some() || data.background_luminance.is_some() || data.stimuli_count.is_some();
    if has_test_params {
        ry += 6.0;
        s.push_str(&txt(
            px + stats_w / 2.0,
            ry,
            "Test Parameters",
            TEXT_LABEL,
            13.0,
            "middle",
            "bold",
        ));
        ry += lh;

        if let Some(size) = &data.stimulus_size {
            row!("Stimulus", &format!("Goldmann {size}"), TEXT_PRIMARY);
        }
        if let Some(bg) = data.background_luminance {
            row!("Background", &format!("{bg:.0} cd/m\u{b2}"), TEXT_PRIMARY);
        }
        if let Some(count) = data.stimuli_count {
            let retested = data
                .stimuli_retested
                .map_or(String::new(), |r| format!(" ({r} retested)"));
            row!("Stimuli", &format!("{count}{retested}"), TEXT_PRIMARY);
        }
    }

    // Reliability section
    ry += 6.0;
    s.push_str(&txt(
        px + stats_w / 2.0,
        ry,
        "Reliability",
        TEXT_LABEL,
        13.0,
        "middle",
        "bold",
    ));
    ry += lh;

    // Fixation loss with fraction
    let fix_s = match (data.fixation_lost, data.fixation_checked) {
        (Some(lost), Some(checked)) => {
            let flag = match data.fixation_loss {
                Some(true) => " EXCESSIVE",
                _ => "",
            };
            format!("{lost}/{checked}{flag}")
        }
        _ => match data.fixation_loss {
            Some(true) => "EXCESSIVE".into(),
            Some(false) => "OK".into(),
            None => "N/A".into(),
        },
    };
    let fix_c = match data.fixation_loss {
        Some(true) => RED,
        Some(false) => GREEN,
        None => TEXT_DIM,
    };
    row!("Fixation Loss", &fix_s, fix_c);

    // False Positives with fraction
    let fp_s = match (data.fp_quantity, data.fp_catch_trials) {
        (Some(q), Some(t)) => {
            let pct = data
                .false_pos
                .map(|v| format!(" ({:.0}%)", v * 100.0))
                .unwrap_or_default();
            format!("{q}/{t}{pct}")
        }
        _ => data.false_pos.map_or_else(
            || match data.fp_flag {
                Some(true) => "EXCESSIVE".into(),
                Some(false) => "OK".into(),
                None => "N/A".into(),
            },
            |v| format!("{:.0}%", v * 100.0),
        ),
    };
    let fp_c = match (data.false_pos, data.fp_flag) {
        (Some(v), _) if v > 0.25 => RED,
        (Some(v), _) if v > 0.15 => ORANGE,
        (Some(_), _) | (_, Some(false)) => GREEN,
        (_, Some(true)) => RED,
        _ => TEXT_DIM,
    };
    row!("False Pos", &fp_s, fp_c);

    // False Negatives with fraction
    let fn_s = match (data.fn_quantity, data.fn_catch_trials) {
        (Some(q), Some(t)) => {
            let pct = data
                .false_neg
                .map(|v| format!(" ({:.0}%)", v * 100.0))
                .unwrap_or_default();
            format!("{q}/{t}{pct}")
        }
        _ => data.false_neg.map_or_else(
            || match data.fn_flag {
                Some(true) => "EXCESSIVE".into(),
                Some(false) => "OK".into(),
                None => "N/A".into(),
            },
            |v| format!("{:.0}%", v * 100.0),
        ),
    };
    let fn_c = match (data.false_neg, data.fn_flag) {
        (Some(v), _) if v > 0.33 => RED,
        (Some(v), _) if v > 0.20 => ORANGE,
        (Some(_), _) | (_, Some(false)) => GREEN,
        (_, Some(true)) => RED,
        _ => TEXT_DIM,
    };
    row!("False Neg", &fn_s, fn_c);

    if let Some(fix_method) = &data.fixation_method {
        row!("Fixation", fix_method.as_str(), TEXT_PRIMARY);
    }

    if !data.test_strategy.is_suprathreshold() {
        ry += 6.0;
        s.push_str(&txt(
            px + stats_w / 2.0,
            ry,
            "Probability Symbols",
            TEXT_LABEL,
            13.0,
            "middle",
            "bold",
        ));
        ry += lh;
        for sig in Significance::ALL_ABNORMAL {
            let mut d = String::new();
            push_bitmap_path(&mut d, sig.bitmap(), px + 12.0, ry - 9.0, 18.0);
            s.push_str(&rect(px + 12.0, ry - 9.0, 18.0, 18.0, PAPER, 0.0));
            s.push_str(&bitmap_path_element(&d));
            s.push_str(&txt(px + 42.0, ry, sig.label(), TEXT_PRIMARY, 13.0, "start", "normal"));
            ry += lh;
        }
    }

    s
}
