//! Verbatim map layouts and color palettes ported from `assets/index.html:4846-5151`.

use serde::{Deserialize, Serialize};

pub const WIND: [f32; 2] = [0.75, 0.3];

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct MapLayout {
    pub lx: &'static [f32],
    pub lz: &'static [f32],
    pub main_x: f32,
    pub main_z: f32,
    pub compound: [f32; 2],
    pub mosque: Option<[f32; 4]>,
    pub market: [f32; 2],
    pub cp: [f32; 2],
    pub lz_e: [f32; 2],
    pub lz_w: [f32; 2],
}

#[derive(Debug, Clone, Copy)]
pub struct TowerSpec {
    pub prob: f32,
    pub floors_min: f32,
    pub floors_max: f32,
    pub min_w: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct MapFull {
    pub key: &'static str,
    pub name: &'static str,
    pub tag: &'static str,
    pub seed: u32,
    pub amp: f32,
    pub ridge: f32,
    pub rough: f32,
    pub town_r: f32,
    pub pal: &'static str,
    pub density: f32,
    pub shop_floors: [f32; 2],
    pub house_floors: [f32; 2],
    pub lot_split: f32,
    pub palms: f32,
    pub trees: f32,
    pub scrub: f32,
    pub coast_x: Option<f32>,
    pub towers: Option<TowerSpec>,
    pub layout: MapLayout,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub key: &'static str,
    pub plaster: [[f32; 3]; 10],
    pub g0: [f32; 3],
    pub g1: [f32; 3],
    pub scrub_c: [f32; 3],
    pub town_c: [f32; 3],
}

pub const PALETTES: [Palette; 6] = [
    Palette {
        key: "sand",
        plaster: [
            [0.80, 0.72, 0.60], [0.75, 0.67, 0.55], [0.83, 0.78, 0.69], [0.70, 0.62, 0.51], [0.64, 0.63, 0.60],
            [0.66, 0.54, 0.41], [0.87, 0.85, 0.79], [0.81, 0.70, 0.62], [0.68, 0.70, 0.70], [0.76, 0.71, 0.63],
        ],
        g0: [0.76, 0.67, 0.53],
        g1: [0.62, 0.54, 0.42],
        scrub_c: [0.50, 0.47, 0.36],
        town_c: [0.66, 0.585, 0.475],
    },
    Palette {
        key: "green",
        plaster: [
            [0.72, 0.70, 0.58], [0.66, 0.64, 0.52], [0.78, 0.76, 0.68], [0.58, 0.58, 0.48], [0.62, 0.60, 0.52],
            [0.55, 0.50, 0.40], [0.80, 0.79, 0.72], [0.60, 0.62, 0.55], [0.68, 0.66, 0.60], [0.70, 0.68, 0.60],
        ],
        g0: [0.40, 0.52, 0.28],
        g1: [0.26, 0.37, 0.19],
        scrub_c: [0.30, 0.44, 0.22],
        town_c: [0.44, 0.50, 0.32],
    },
    Palette {
        key: "stone",
        plaster: [
            [0.74, 0.71, 0.65], [0.68, 0.65, 0.60], [0.80, 0.77, 0.71], [0.62, 0.59, 0.55], [0.70, 0.66, 0.58],
            [0.58, 0.55, 0.50], [0.84, 0.82, 0.78], [0.66, 0.63, 0.60], [0.72, 0.68, 0.62], [0.78, 0.74, 0.68],
        ],
        g0: [0.70, 0.66, 0.58],
        g1: [0.55, 0.52, 0.46],
        scrub_c: [0.48, 0.47, 0.42],
        town_c: [0.62, 0.59, 0.53],
    },
    Palette {
        key: "concrete",
        plaster: [
            [0.70, 0.70, 0.69], [0.62, 0.63, 0.63], [0.78, 0.77, 0.75], [0.55, 0.57, 0.58], [0.66, 0.64, 0.60],
            [0.50, 0.52, 0.54], [0.82, 0.81, 0.79], [0.58, 0.60, 0.62], [0.72, 0.69, 0.64], [0.64, 0.66, 0.67],
        ],
        g0: [0.66, 0.63, 0.56],
        g1: [0.52, 0.50, 0.45],
        scrub_c: [0.46, 0.48, 0.42],
        town_c: [0.60, 0.59, 0.56],
    },
    Palette {
        key: "rust",
        plaster: [
            [0.58, 0.56, 0.54], [0.50, 0.48, 0.47], [0.66, 0.62, 0.58], [0.44, 0.46, 0.48], [0.62, 0.50, 0.40],
            [0.54, 0.52, 0.50], [0.70, 0.68, 0.66], [0.48, 0.50, 0.52], [0.60, 0.46, 0.36], [0.56, 0.58, 0.58],
        ],
        g0: [0.78, 0.75, 0.68],
        g1: [0.62, 0.60, 0.55],
        scrub_c: [0.56, 0.54, 0.48],
        town_c: [0.68, 0.66, 0.60],
    },
    Palette {
        key: "coast",
        plaster: [
            [0.90, 0.89, 0.85], [0.86, 0.85, 0.80], [0.93, 0.92, 0.88], [0.80, 0.84, 0.86], [0.84, 0.78, 0.66],
            [0.72, 0.78, 0.80], [0.94, 0.93, 0.90], [0.82, 0.74, 0.62], [0.88, 0.86, 0.78], [0.76, 0.80, 0.74],
        ],
        g0: [0.74, 0.69, 0.55],
        g1: [0.58, 0.56, 0.42],
        scrub_c: [0.46, 0.50, 0.34],
        town_c: [0.72, 0.67, 0.56],
    },
];

pub fn palette_by_key(key: &str) -> &'static Palette {
    PALETTES.iter().find(|p| p.key == key).unwrap_or(&PALETTES[0])
}

pub const MAPS_FULL: [MapFull; 6] = [
    MapFull {
        key: "kharam", name: "KHARAM", tag: "Desert town", seed: 90210,
        amp: 1.0, ridge: 1.0, rough: 1.0, town_r: 470.0, pal: "sand", density: 1.0,
        shop_floors: [2.0, 5.99], house_floors: [1.0, 3.99], lot_split: 34.0,
        palms: 1.0, trees: 0.5, scrub: 1.0, coast_x: None, towers: None,
        layout: MapLayout {
            lx: &[-440.0, -270.0, -135.0, 0.0, 135.0, 270.0, 440.0],
            lz: &[-440.0, -240.0, -115.0, 0.0, 115.0, 240.0, 440.0],
            main_x: 0.0, main_z: 0.0, compound: [-70.0, 171.0],
            mosque: Some([14.0, -84.0, 78.0, -14.0]),
            market: [-26.0, -26.0], cp: [330.0, 0.0], lz_e: [410.0, -42.0], lz_w: [-450.0, 70.0],
        },
    },
    MapFull {
        key: "ashford", name: "ASHFORD RIDGE", tag: "Green highlands", seed: 44711,
        amp: 2.2, ridge: 2.4, rough: 1.7, town_r: 430.0, pal: "green", density: 0.62,
        shop_floors: [1.0, 3.99], house_floors: [1.0, 2.99], lot_split: 52.0,
        palms: 0.15, trees: 2.2, scrub: 1.8, coast_x: None, towers: None,
        layout: MapLayout {
            lx: &[-420.0, -250.0, -90.0, 80.0, 250.0, 420.0],
            lz: &[-400.0, -230.0, -70.0, 110.0, 290.0, 420.0],
            main_x: -90.0, main_z: -70.0, compound: [130.0, -250.0],
            mosque: None,
            market: [-90.0, 130.0], cp: [-380.0, -70.0], lz_e: [430.0, 250.0], lz_w: [-455.0, -200.0],
        },
    },
    MapFull {
        key: "hadran", name: "HADRAN OLD CITY", tag: "Dense stone city", seed: 13370,
        amp: 0.3, ridge: 0.35, rough: 0.7, town_r: 470.0, pal: "stone", density: 1.2,
        shop_floors: [3.0, 6.99], house_floors: [2.0, 4.99], lot_split: 24.0,
        palms: 0.4, trees: 0.25, scrub: 0.5, coast_x: None, towers: None,
        layout: MapLayout {
            lx: &[-430.0, -325.0, -215.0, -108.0, 0.0, 108.0, 215.0, 325.0, 430.0],
            lz: &[-420.0, -315.0, -205.0, -100.0, 0.0, 100.0, 205.0, 315.0, 420.0],
            main_x: 0.0, main_z: 0.0, compound: [-160.0, -255.0],
            mosque: Some([-58.0, 148.0, 12.0, 214.0]),
            market: [128.0, 62.0], cp: [0.0, 395.0], lz_e: [440.0, 80.0], lz_w: [-450.0, -90.0],
        },
    },
    MapFull {
        key: "zahra", name: "ZAHRA HEIGHTS", tag: "Half-built high-rise", seed: 51224,
        amp: 0.5, ridge: 0.4, rough: 0.55, town_r: 470.0, pal: "concrete", density: 0.95,
        shop_floors: [2.0, 7.99], house_floors: [1.0, 4.99], lot_split: 40.0,
        palms: 0.45, trees: 0.7, scrub: 0.6, coast_x: None,
        towers: Some(TowerSpec { prob: 0.42, floors_min: 6.0, floors_max: 14.99, min_w: 13.0 }),
        layout: MapLayout {
            lx: &[-450.0, -300.0, -130.0, 50.0, 230.0, 450.0],
            lz: &[-440.0, -270.0, -80.0, 110.0, 290.0, 450.0],
            main_x: 50.0, main_z: -80.0, compound: [-215.0, 200.0],
            mosque: None,
            market: [140.0, 200.0], cp: [-440.0, -80.0], lz_e: [440.0, -190.0], lz_w: [-465.0, 230.0],
        },
    },
    MapFull {
        key: "rashid", name: "RASHID WORKS", tag: "Industrial flats", seed: 7771,
        amp: 0.45, ridge: 0.3, rough: 0.8, town_r: 460.0, pal: "rust", density: 0.72,
        shop_floors: [1.0, 2.99], house_floors: [1.0, 1.99], lot_split: 62.0,
        palms: 0.2, trees: 0.35, scrub: 0.7, coast_x: None, towers: None,
        layout: MapLayout {
            lx: &[-450.0, -230.0, -40.0, 150.0, 440.0],
            lz: &[-430.0, -210.0, 10.0, 230.0, 445.0],
            main_x: -40.0, main_z: 10.0, compound: [70.0, 250.0],
            mosque: None,
            market: [-230.0, 10.0], cp: [-430.0, 10.0], lz_e: [430.0, -300.0], lz_w: [-460.0, 300.0],
        },
    },
    MapFull {
        key: "marsa", name: "MARSA SANDS", tag: "Coastal town", seed: 30517,
        amp: 0.8, ridge: 0.6, rough: 0.7, town_r: 470.0, pal: "coast", density: 0.9,
        shop_floors: [2.0, 4.99], house_floors: [1.0, 2.99], lot_split: 36.0,
        palms: 1.3, trees: 0.35, scrub: 0.8, coast_x: Some(480.0), towers: None,
        layout: MapLayout {
            lx: &[-440.0, -280.0, -130.0, 20.0, 170.0, 300.0],
            lz: &[-430.0, -250.0, -90.0, 70.0, 230.0, 420.0],
            main_x: 20.0, main_z: -90.0, compound: [235.0, 150.0],
            mosque: Some([-90.0, -60.0, -30.0, -10.0]),
            market: [95.0, 150.0], cp: [-430.0, -90.0], lz_e: [432.0, -330.0], lz_w: [432.0, 372.0],
        },
    },
];

/// Generate deterministic town lots/building footprints from a map layout.
/// Ports the block-subdivision geometry contract (`index.html:5400+`) cleanly
/// into pure Rust so both collision boxes and 3D chunk meshes share one source.
#[derive(Debug, Clone, Copy)]
pub struct BuildingLot {
    pub x0: f32,
    pub z0: f32,
    pub x1: f32,
    pub z1: f32,
    pub floors: u8,
    pub is_shop: bool,
    pub is_tower: bool,
    pub color_idx: u8,
}

pub fn generate_lots(map: &MapFull) -> Vec<BuildingLot> {
    use crate::terrain::SeedRng;
    let mut rng = SeedRng::new(map.seed.wrapping_add(17));
    let mut lots = Vec::new();
    let road_pad = 9.0_f32;
    let lx = map.layout.lx;
    let lz = map.layout.lz;

    for xi in 0..lx.len().saturating_sub(1) {
        for zi in 0..lz.len().saturating_sub(1) {
            let bx0 = lx[xi] + road_pad;
            let bx1 = lx[xi + 1] - road_pad;
            let bz0 = lz[zi] + road_pad;
            let bz1 = lz[zi + 1] - road_pad;
            if bx1 - bx0 < 14.0 || bz1 - bz0 < 14.0 {
                continue;
            }
            let cx = (bx0 + bx1) * 0.5;
            let cz = (bz0 + bz1) * 0.5;
            // Leave market square and compound yard open.
            if (cx - map.layout.market[0]).hypot(cz - map.layout.market[1]) < 34.0 {
                continue;
            }
            if (cx - map.layout.compound[0]).hypot(cz - map.layout.compound[1]) < 38.0 {
                continue;
            }
            let nx = ((bx1 - bx0) / map.lot_split).round().max(1.0) as usize;
            let nz = ((bz1 - bz0) / map.lot_split).round().max(1.0) as usize;
            let cw = (bx1 - bx0) / nx as f32;
            let cd = (bz1 - bz0) / nz as f32;

            for ix in 0..nx {
                for iz in 0..nz {
                    if rng.next_f32() > map.density * 0.85 {
                        continue;
                    }
                    let margin = 2.0_f32;
                    let x0 = bx0 + ix as f32 * cw + margin;
                    let x1 = bx0 + (ix + 1) as f32 * cw - margin;
                    let z0 = bz0 + iz as f32 * cd + margin;
                    let z1 = bz0 + (iz + 1) as f32 * cd - margin;
                    if x1 - x0 < 6.0 || z1 - z0 < 6.0 {
                        continue;
                    }
                    let near_main = (cx - map.layout.main_x).abs() < 60.0
                        || (cz - map.layout.main_z).abs() < 60.0;
                    let mut is_tower = false;
                    let floors_f = if let Some(t) = map.towers {
                        if (x1 - x0).min(z1 - z0) >= t.min_w && rng.next_f32() < t.prob {
                            is_tower = true;
                            rng.range(t.floors_min, t.floors_max)
                        } else if near_main {
                            rng.range(map.shop_floors[0], map.shop_floors[1])
                        } else {
                            rng.range(map.house_floors[0], map.house_floors[1])
                        }
                    } else if near_main {
                        rng.range(map.shop_floors[0], map.shop_floors[1])
                    } else {
                        rng.range(map.house_floors[0], map.house_floors[1])
                    };
                    lots.push(BuildingLot {
                        x0,
                        z0,
                        x1,
                        z1,
                        floors: floors_f.floor().clamp(1.0, 16.0) as u8,
                        is_shop: near_main && !is_tower,
                        is_tower,
                        color_idx: (rng.next_f32() * 10.0) as u8 % 10,
                    });
                }
            }
        }
    }
    lots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_and_lots_generate_cleanly() {
        for m in &MAPS_FULL {
            let lots = generate_lots(m);
            assert!(!lots.is_empty(), "expected lots for {}", m.key);
            let pal = palette_by_key(m.pal);
            assert_eq!(pal.key, m.pal);
        }
    }
}
