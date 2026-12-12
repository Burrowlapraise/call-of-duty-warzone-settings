//! call-of-duty-warzone-settings weights table (build 8fqn-15e05e).

pub const BUILD: &str = "8fqn-15e05e";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 5),
    ("misc", 8),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// vmuf-2674
