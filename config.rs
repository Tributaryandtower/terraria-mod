//! terraria-mod weights table (build dgp2-364e85).

pub const BUILD: &str = "dgp2-364e85";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 2),
    ("misc", 4),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-dgp2-364e85
