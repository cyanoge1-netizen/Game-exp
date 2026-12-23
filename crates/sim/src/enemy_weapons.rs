//! Enemy small-arms table (`EWEAP`, `GUN_MIX`, `pickGun`) ported from
//! `assets/index.html:12496-12605`. These are the guns carried by hostile Humans;
//! vehicle/helo weapons are handled separately in `combat`/`entities`.

use crate::terrain::SeedRng;

#[derive(Debug, Clone, Copy)]
pub struct EnemyWeaponSpec {
    pub key: &'static str,
    pub label: &'static str,
    pub burst: [u16; 2],
    pub gap: f32,
    pub cd: [f32; 2],
    pub dmg: [f32; 2],
    pub acc: f32,
    pub band: [f32; 2],
    pub range: f32,
    pub w: f32,
    pub col: [f32; 3],
    pub every: u8,
    pub snd: &'static str,
    pub heavy: bool,
    pub dug: bool,
    pub rush: bool,
    pub pellets: u8,
}

pub const EWEAP_AK: EnemyWeaponSpec = EnemyWeaponSpec {
    key: "ak", label: "AK-47", burst: [3, 6], gap: 0.11, cd: [0.85, 2.1], dmg: [8.0, 15.0], acc: 1.0,
    band: [12.0, 200.0], range: 300.0, w: 0.12, col: [1.0, 0.55, 0.35], every: 3, snd: "rifle",
    heavy: false, dug: false, rush: false, pellets: 0,
};

pub const EWEAP: [EnemyWeaponSpec; 7] = [
    EWEAP_AK,
    EnemyWeaponSpec { key: "akm", label: "AKM", burst: [2, 4], gap: 0.14, cd: [1.0, 2.5], dmg: [10.0, 18.0], acc: 1.15, band: [18.0, 230.0], range: 330.0, w: 0.13, col: [1.0, 0.6, 0.35], every: 3, snd: "rifle", heavy: false, dug: false, rush: false, pellets: 0 },
    EnemyWeaponSpec { key: "smg", label: "PPSH", burst: [7, 14], gap: 0.06, cd: [0.9, 1.9], dmg: [5.0, 9.0], acc: 0.62, band: [5.0, 85.0], range: 130.0, w: 0.1, col: [1.0, 0.72, 0.42], every: 2, snd: "smg", heavy: false, dug: false, rush: true, pellets: 0 },
    EnemyWeaponSpec { key: "sg", label: "SAIGA", burst: [1, 2], gap: 0.55, cd: [1.0, 2.0], dmg: [24.0, 44.0], acc: 1.4, band: [4.0, 45.0], range: 58.0, w: 0.17, col: [1.0, 0.66, 0.34], every: 1, snd: "sg", heavy: false, dug: false, rush: true, pellets: 6 },
    EnemyWeaponSpec { key: "rpk", label: "RPK", burst: [7, 15], gap: 0.085, cd: [1.8, 3.4], dmg: [9.0, 16.0], acc: 0.95, band: [45.0, 310.0], range: 370.0, w: 0.14, col: [1.0, 0.58, 0.3], every: 2, snd: "mg", heavy: false, dug: false, rush: false, pellets: 0 },
    EnemyWeaponSpec { key: "pkm", label: "PKM", burst: [11, 24], gap: 0.068, cd: [2.2, 4.4], dmg: [13.0, 23.0], acc: 0.9, band: [70.0, 430.0], range: 470.0, w: 0.21, col: [1.0, 0.48, 0.24], every: 2, snd: "mg", heavy: true, dug: true, rush: false, pellets: 0 },
    EnemyWeaponSpec { key: "svd", label: "SVD", burst: [1, 1], gap: 0.0, cd: [1.7, 3.4], dmg: [40.0, 62.0], acc: 2.4, band: [120.0, 540.0], range: 570.0, w: 0.16, col: [1.0, 0.86, 0.52], every: 1, snd: "svd", heavy: true, dug: true, rush: false, pellets: 0 },
];

/// Weighted 16-entry list exactly as `GUN_MIX` in the JS (repeated entries = weights).
pub const GUN_MIX: [&str; 16] = [
    "ak", "ak", "ak", "ak", "ak", "akm", "akm", "ak", "smg", "smg", "rpk", "sg", "pkm", "ak", "akm", "svd",
];

pub fn by_key(key: &str) -> &'static EnemyWeaponSpec {
    if key == "rifle" {
        return &EWEAP[0];
    }
    EWEAP.iter().find(|w| w.key == key).unwrap_or(&EWEAP[0])
}

/// `pickGun()`: uniform pick over the `GUN_MIX` table.
pub fn pick_gun(rng: &mut SeedRng) -> &'static EnemyWeaponSpec {
    let i = ((rng.next_f32() * GUN_MIX.len() as f32) as usize).min(GUN_MIX.len() - 1);
    by_key(GUN_MIX[i])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eweap_matches_js_numbers() {
        assert_eq!(EWEAP.len(), 7);
        let sg = by_key("sg");
        assert_eq!(sg.pellets, 6);
        assert_eq!(sg.range, 58.0);
        let pkm = by_key("pkm");
        assert_eq!(pkm.burst, [11, 24]);
        assert!(pkm.heavy && pkm.dug);
        assert_eq!(by_key("rifle").key, "ak");
        assert_eq!(GUN_MIX.len(), 16);
    }

    #[test]
    fn pick_gun_only_returns_table_guns() {
        let mut rng = SeedRng::new(123);
        for _ in 0..100 {
            let g = pick_gun(&mut rng);
            assert!(EWEAP.iter().any(|w| w.key == g.key));
        }
    }
}
