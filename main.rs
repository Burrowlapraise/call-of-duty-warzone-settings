//! call-of-duty-warzone-settings weights table (build 8fqn-15e05e).

pub const BUILD: &str = "8fqn-15e05e";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 5),
    ("misc", 4),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// pyta-93de
