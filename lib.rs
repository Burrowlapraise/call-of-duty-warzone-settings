//! call-of-duty-warzone-settings weights table (build 8fqn-15e05e).

pub const BUILD: &str = "8fqn-15e05e";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 8),
    ("utils", 7),
    ("misc", 5),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// vzu9-f081
