use std::fmt::Write as _;

/// 6x8 dither bitmap; each row is a 6-bit mask with the leftmost column in bit 5.
pub type Bitmap = [u8; 8];

/// Grayscale tones from white (>= 41 dB) to black (<= 0 dB), one per 5 dB band.
pub const TONES: [Bitmap; 10] = [
    [
        0b000000, 0b000000, 0b000000, 0b000000, 0b000000, 0b000000, 0b000000, 0b000000,
    ],
    [
        0b000000, 0b000000, 0b000000, 0b000000, 0b001000, 0b000000, 0b000000, 0b000000,
    ],
    [
        0b000000, 0b000000, 0b010000, 0b000000, 0b000000, 0b000010, 0b000000, 0b000000,
    ],
    [
        0b000000, 0b000000, 0b010010, 0b000000, 0b000000, 0b010010, 0b000000, 0b000000,
    ],
    [
        0b000000, 0b000100, 0b000000, 0b000010, 0b010000, 0b000101, 0b000000, 0b010000,
    ],
    [
        0b000010, 0b000101, 0b101010, 0b010001, 0b100010, 0b010100, 0b101000, 0b010101,
    ],
    [
        0b101010, 0b010101, 0b101010, 0b010101, 0b101010, 0b010101, 0b101010, 0b010101,
    ],
    [
        0b010010, 0b111010, 0b011111, 0b110110, 0b111011, 0b011111, 0b110101, 0b101110,
    ],
    [
        0b110111, 0b111111, 0b111111, 0b110111, 0b101111, 0b111101, 0b111011, 0b111111,
    ],
    [
        0b111111, 0b111111, 0b111111, 0b111111, 0b111111, 0b111111, 0b111111, 0b111111,
    ],
];

const NORMAL_DOT: Bitmap = [
    0b000000, 0b000000, 0b000000, 0b000000, 0b000100, 0b000000, 0b000000, 0b000000,
];

pub fn tone_for_db(db: f32) -> usize {
    let db = db.round() as i32;
    if db <= 0 {
        TONES.len() - 1
    } else {
        (9 - (db + 4) / 5).max(0) as usize
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Significance {
    Normal,
    P5,
    P2,
    P1,
    P05,
}

impl Significance {
    pub const ALL_ABNORMAL: [Self; 4] = [Self::P5, Self::P2, Self::P1, Self::P05];

    /// DICOM stores the probability in percent; 0 means "not significant".
    pub fn from_percent(p: f32) -> Self {
        match p {
            p if p <= 0.0 => Self::Normal,
            p if p <= 0.5 => Self::P05,
            p if p <= 1.0 => Self::P1,
            p if p <= 2.0 => Self::P2,
            p if p <= 5.0 => Self::P5,
            _ => Self::Normal,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::P5 => "P < 5%",
            Self::P2 => "P < 2%",
            Self::P1 => "P < 1%",
            Self::P05 => "P < 0.5%",
        }
    }

    pub fn bitmap(self) -> Bitmap {
        match self {
            Self::Normal => NORMAL_DOT,
            Self::P5 => TONES[3],
            Self::P2 => TONES[5],
            Self::P1 => TONES[7],
            Self::P05 => TONES[9],
        }
    }
}

/// Appends SVG path data drawing the set pixels of `bitmap` stretched over the given square.
pub fn push_bitmap_path(d: &mut String, bitmap: Bitmap, x: f32, y: f32, size: f32) {
    let (pw, ph) = (size / 6.0, size / 8.0);
    for (row, bits) in bitmap.iter().enumerate() {
        let mut col = 0;
        while col < 6 {
            if bits & (0b100000 >> col) == 0 {
                col += 1;
                continue;
            }
            let start = col;
            while col < 6 && bits & (0b100000 >> col) != 0 {
                col += 1;
            }
            let (rx, ry, rw) = (x + start as f32 * pw, y + row as f32 * ph, (col - start) as f32 * pw);
            let _ = write!(d, "M{rx:.2} {ry:.2}h{rw:.2}v{ph:.2}h{:.2}z", -rw);
        }
    }
}

/// Black dither pixels as a single non-antialiased path, so neighbouring tiles join without seams.
pub fn bitmap_path_element(d: &str) -> String {
    format!(r#"<path d="{d}" fill="black" shape-rendering="crispEdges"/>"#)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tone_bands() {
        let cases = [
            (-1.0, 9),
            (0.0, 9),
            (0.4, 9),
            (1.0, 8),
            (5.0, 8),
            (6.0, 7),
            (25.0, 4),
            (25.4, 4),
            (26.0, 3),
            (30.0, 3),
            (30.6, 2),
            (40.0, 1),
            (41.0, 0),
            (50.0, 0),
        ];
        for (db, tone) in cases {
            assert_eq!(tone_for_db(db), tone, "{db} dB");
        }
    }

    #[test]
    fn significance_from_percent() {
        assert_eq!(Significance::from_percent(0.0), Significance::Normal);
        assert_eq!(Significance::from_percent(0.5), Significance::P05);
        assert_eq!(Significance::from_percent(1.0), Significance::P1);
        assert_eq!(Significance::from_percent(2.0), Significance::P2);
        assert_eq!(Significance::from_percent(5.0), Significance::P5);
        assert_eq!(Significance::from_percent(10.0), Significance::Normal);
    }
}
