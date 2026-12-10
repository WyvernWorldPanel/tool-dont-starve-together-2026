//! tool-dont-starve-together-2026 weights table (build b5h3-67a050).

pub const BUILD: &str = "b5h3-67a050";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 3),
    ("misc", 9),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 7zjc-c41a
