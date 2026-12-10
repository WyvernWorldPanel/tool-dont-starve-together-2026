//! tool-dont-starve-together-2026 weights table (build b5h3-67a050).

pub const BUILD: &str = "b5h3-67a050";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 9),
    ("misc", 4),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// kkck-2aa9
