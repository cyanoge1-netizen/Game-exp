//! Verbatim constants extracted from `assets/index.html` (Spectre Overwatch v1.2).
//! Source line numbers are annotated beside each group for the follow-up port.

/// Thermal / FPS policy defaults for the native Android port.
pub const DEFAULT_SHADOW_RES_MOBILE: u32 = 512; // WebView used 1024 on touch (index.html:4701)
pub const DEFAULT_SHADOW_RES_DESKTOP: u32 = 2048;
pub const DEMO_FPS_CAP: u32 = 15; // Brief / End background demo cap
pub const HUD_DPR_TOUCH: f32 = 1.0; // WebView capped HUD at 2.0 (index.html:22522)
pub const RENDER_SCALE_MIN_TOUCH: f32 = 0.40;
pub const RENDER_SCALE_MIN_DESKTOP: f32 = 0.55;
pub const FIXED_DT_CAP_SECS: f32 = 0.05;
pub const SIM_FIXED_DT_SECS: f32 = 1.0 / 60.0;
pub const FX_BUDGET_PER_TICK: u32 = 6;
pub const NAV_BUDGET_PER_TICK: u32 = 11;

/// Ceiling / sea / world constants (index.html:5093, 5175, 5338, 10031-10032, 16318-16322).
pub const SEA_Y: f32 = -1.6;
pub const CHUNK_SIZE: f32 = 160.0;
pub const MAX_CRATERS: usize = 14;
pub const SAM_CEILING: f32 = 2100.0;
pub const AAA_CEILING: f32 = 2000.0;
pub const SAT_VIEW_ALT: f32 = 1500.0;
pub const SUN_RAW: [f32; 3] = [0.72, 0.42, -0.55];

/// Zoom steps (index.html:9204, 9207).
pub const ZOOM_WIDE_DEG: f32 = 16.0;
pub const ZOOMS: [f32; 6] = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0];

/// Orbit clamping multipliers (index.html:18997).
pub const ORBIT_R_MIN_MULT: f32 = 0.45;
pub const ORBIT_R_MAX_MULT: f32 = 1.70;
pub const ORBIT_SLEW_SPEED: f32 = 28.0;
pub const AIM_MAX_RADIUS: f32 = 1250.0;
pub const AIM_MAX_RADIUS_HELO_LOCK: f32 = 1600.0;

/// Custom Armory yield range (index.html:10335-10336).
pub const YIELD_MIN_T: f32 = 0.05;
pub const YIELD_MAX_T: f32 = 20_000.0;

/// Fog / lighting defaults.
pub const FOG_COLOR_THERMAL: [f32; 3] = [0.36, 0.36, 0.36];
pub const FOG_COLOR_TV: [f32; 3] = [0.62, 0.57, 0.52];
pub const FOG_DENSITY_THERMAL: f32 = 0.00026;
pub const FOG_DENSITY_TV: f32 = 0.00034;
pub const SUN_COLOR: [f32; 3] = [2.9, 2.25, 1.6];
pub const SKY_COLOR: [f32; 3] = [0.3, 0.36, 0.46];
pub const GND_COLOR: [f32; 3] = [0.26, 0.21, 0.16];

/// Bloom & composite thresholds (index.html:4484-4524).
pub const BLOOM_THRESH_THERMAL_B: f32 = 0.62;
pub const BLOOM_WEIGHT_THERMAL_B: f32 = 1.10;
pub const BLOOM_THRESH_THERMAL_A: f32 = 0.75;
pub const BLOOM_WEIGHT_THERMAL_A: f32 = 0.60;
pub const BLOOM_THRESH_TV_B: f32 = 0.62;
pub const BLOOM_WEIGHT_TV_B: f32 = 1.20;
pub const BLOOM_THRESH_TV_A: f32 = 0.80;
pub const BLOOM_WEIGHT_TV_A: f32 = 0.80;

/// Crate / rarity / progression constants (index.html:25191-25202).
pub const CRATE_PITY_LIMIT: u32 = 10;
pub const CRATE_ODDS_STD: [f32; 5] = [60.0, 28.0, 9.0, 2.2, 0.8];
pub const CRATE_ODDS_GOLD: [f32; 5] = [0.0, 52.0, 32.0, 13.0, 3.0];

/// Original `localStorage` save keys verbatim (index.html:24008-24009, 24085, 25335, 26134).
pub const SAVE_KEY_LOCKER: &str = "ac130.locker.v1";
pub const SAVE_KEY_SCORES: &str = "ac130.scores.v1";
pub const SAVE_KEY_PLAYER_NAME: &str = "ac130.name";
pub const SAVE_KEY_PENDING_SCORES: &str = "ac130.pending.v1";
pub const SAVE_KEY_DEV_UNLOCK: &str = "ac130.dev";
pub const SAVE_KEY_NATIVE_SETTINGS: &str = "spectre.settings.json";
pub const LB_MAX_LOCAL_ROWS: usize = 200;
pub const LB_MAX_PENDING_ROWS: usize = 40;

#[derive(Debug, Clone, Copy)]
pub struct DiffSpec {
    pub name: &'static str,
    pub enemy_acc: f32,
    pub enemy_max: f32,
    pub sam_rate: f32,
    pub friendly_hp: f32,
}

pub const DIFFS: [DiffSpec; 3] = [
    DiffSpec { name: "RECRUIT", enemy_acc: 0.45, enemy_max: 0.75, sam_rate: 0.60, friendly_hp: 150.0 },
    DiffSpec { name: "REGULAR", enemy_acc: 0.75, enemy_max: 1.00, sam_rate: 1.00, friendly_hp: 105.0 },
    DiffSpec { name: "VETERAN", enemy_acc: 1.05, enemy_max: 1.25, sam_rate: 1.40, friendly_hp: 85.0 },
];

#[derive(Debug, Clone, Copy)]
pub struct MapMeta {
    pub key: &'static str,
    pub name: &'static str,
    pub seed: u32,
    pub amp: f32,
    pub ridge: f32,
    pub rough: f32,
    pub town_r: f32,
    pub pal: &'static str,
    pub density: f32,
    pub coast_x: Option<f32>,
}

pub const MAPS: [MapMeta; 6] = [
    MapMeta { key: "kharam", name: "KHARAM", seed: 90210, amp: 1.0, ridge: 1.0, rough: 1.0, town_r: 470.0, pal: "sand", density: 1.0, coast_x: None },
    MapMeta { key: "ashford", name: "ASHFORD RIDGE", seed: 44711, amp: 2.2, ridge: 2.4, rough: 1.7, town_r: 430.0, pal: "green", density: 0.62, coast_x: None },
    MapMeta { key: "hadran", name: "HADRAN OLD CITY", seed: 13370, amp: 0.3, ridge: 0.35, rough: 0.7, town_r: 470.0, pal: "stone", density: 1.2, coast_x: None },
    MapMeta { key: "zahra", name: "ZAHRA HEIGHTS", seed: 51224, amp: 0.5, ridge: 0.4, rough: 0.55, town_r: 470.0, pal: "concrete", density: 0.95, coast_x: None },
    MapMeta { key: "rashid", name: "RASHID WORKS", seed: 7771, amp: 0.45, ridge: 0.3, rough: 0.8, town_r: 460.0, pal: "rust", density: 0.72, coast_x: None },
    MapMeta { key: "marsa", name: "MARSA SANDS", seed: 30517, amp: 0.8, ridge: 0.6, rough: 0.7, town_r: 470.0, pal: "coast", density: 0.9, coast_x: Some(480.0) },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponKind {
    Shell,
    Rocket,
    Missile,
    Bomb,
    Beam,
    Arc,
    Strike,
}

#[derive(Debug, Clone, Copy)]
pub struct WeaponSpec {
    pub key: &'static str,
    pub name: &'static str,
    pub full: &'static str,
    pub kind: WeaponKind,
    pub fov: f32,
    pub rate: f32,
    pub spread: f32,
    pub speed: f32,
    pub accel: f32,
    pub tof: f32,
    pub mag: u16,
    pub reload: f32,
    pub heat_per: f32,
    pub blast_r: f32,
    pub dmg: f32,
    pub vdmg: [f32; 3],
    pub bdmg: f32,
    pub fling: f32,
    pub fx: f32,
    pub shake: f32,
    pub flash: f32,
    pub fixed_gps: bool,
    pub airburst: f32,
    pub aa_only: bool,
    pub blast_tag: &'static str,
}

pub const WEAPONS_CORE: [WeaponSpec; 18] = [
    WeaponSpec { key: "gau12", name: "25MM", full: "GAU-12 EQUALIZER", kind: WeaponKind::Shell, fov: 4.2, rate: 10.0, spread: 0.0012, speed: 1050.0, accel: 0.0, tof: 0.0, mag: 0, reload: 0.0, heat_per: 0.024, blast_r: 5.0, dmg: 150.0, vdmg: [70.0, 16.0, 3.0], bdmg: 14.0, fling: 6.0, fx: 0.52, shake: 0.12, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "bofors", name: "40MM", full: "L60 BOFORS", kind: WeaponKind::Shell, fov: 7.0, rate: 2.6, spread: 0.0006, speed: 880.0, accel: 0.0, tof: 0.0, mag: 4, reload: 2.4, heat_per: 0.0, blast_r: 10.5, dmg: 280.0, vdmg: [240.0, 110.0, 35.0], bdmg: 120.0, fling: 11.0, fx: 1.35, shake: 0.45, flash: 0.04, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "he" },
    WeaponSpec { key: "m102", name: "105MM", full: "M102 HOWITZER", kind: WeaponKind::Shell, fov: 12.0, rate: 0.3, spread: 0.0003, speed: 520.0, accel: 0.0, tof: 0.0, mag: 1, reload: 4.6, heat_per: 0.0, blast_r: 25.0, dmg: 720.0, vdmg: [1000.0, 700.0, 950.0], bdmg: 700.0, fling: 20.0, fx: 3.4, shake: 1.3, flash: 0.22, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "he" },
    WeaponSpec { key: "gau23", name: "30MM", full: "GAU-23 BUSHMASTER", kind: WeaponKind::Shell, fov: 4.4, rate: 6.5, spread: 0.0009, speed: 1100.0, accel: 0.0, tof: 0.0, mag: 0, reload: 0.0, heat_per: 0.028, blast_r: 6.0, dmg: 180.0, vdmg: [95.0, 34.0, 7.0], bdmg: 28.0, fling: 7.0, fx: 0.66, shake: 0.18, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "griffin", name: "GRIFFIN", full: "AGM-176 GRIFFIN", kind: WeaponKind::Missile, fov: 7.0, rate: 1.0, spread: 0.0, speed: 330.0, accel: 170.0, tof: 0.0, mag: 2, reload: 4.0, heat_per: 0.0, blast_r: 12.0, dmg: 420.0, vdmg: [900.0, 780.0, 700.0], bdmg: 320.0, fling: 13.0, fx: 1.95, shake: 0.6, flash: 0.08, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "shaped" },
    WeaponSpec { key: "m230", name: "30MM", full: "M230 CHAIN GUN", kind: WeaponKind::Shell, fov: 6.0, rate: 10.0, spread: 0.0035, speed: 800.0, accel: 0.0, tof: 0.0, mag: 0, reload: 0.0, heat_per: 0.02, blast_r: 4.6, dmg: 140.0, vdmg: [70.0, 18.0, 4.0], bdmg: 16.0, fling: 6.0, fx: 0.55, shake: 0.08, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "hydra", name: "HYDRA", full: "HYDRA 70 ROCKETS", kind: WeaponKind::Rocket, fov: 9.0, rate: 7.0, spread: 0.011, speed: 620.0, accel: 0.0, tof: 0.0, mag: 19, reload: 9.0, heat_per: 0.0, blast_r: 9.5, dmg: 270.0, vdmg: [230.0, 95.0, 30.0], bdmg: 130.0, fling: 11.0, fx: 1.25, shake: 0.25, flash: 0.03, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "hellfire", name: "HELLFIRE", full: "AGM-114 HELLFIRE", kind: WeaponKind::Missile, fov: 6.0, rate: 1.2, spread: 0.0, speed: 420.0, accel: 230.0, tof: 0.0, mag: 4, reload: 10.0, heat_per: 0.0, blast_r: 12.0, dmg: 400.0, vdmg: [1000.0, 950.0, 1350.0], bdmg: 380.0, fling: 13.0, fx: 2.05, shake: 0.6, flash: 0.08, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "shaped" },
    WeaponSpec { key: "hellfireR", name: "HELLFIRE", full: "AGM-114R HELLFIRE", kind: WeaponKind::Missile, fov: 4.5, rate: 1.0, spread: 0.0, speed: 430.0, accel: 230.0, tof: 0.0, mag: 4, reload: 22.0, heat_per: 0.0, blast_r: 12.5, dmg: 420.0, vdmg: [1000.0, 950.0, 1350.0], bdmg: 400.0, fling: 14.0, fx: 2.15, shake: 0.6, flash: 0.08, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "shaped" },
    WeaponSpec { key: "gbu39", name: "GBU-39", full: "GBU-39 SMALL DIAMETER BOMB", kind: WeaponKind::Bomb, fov: 7.0, rate: 1.0, spread: 0.0, speed: 300.0, accel: 0.0, tof: 7.0, mag: 4, reload: 16.0, heat_per: 0.0, blast_r: 20.0, dmg: 820.0, vdmg: [1300.0, 1200.0, 1200.0], bdmg: 1900.0, fling: 19.0, fx: 3.0, shake: 1.5, flash: 0.22, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "he" },
    WeaponSpec { key: "gbu12", name: "GBU-12", full: "GBU-12 PAVEWAY II", kind: WeaponKind::Bomb, fov: 10.0, rate: 1.0, spread: 0.0, speed: 300.0, accel: 0.0, tof: 10.0, mag: 2, reload: 28.0, heat_per: 0.0, blast_r: 38.0, dmg: 1000.0, vdmg: [1700.0, 1500.0, 1500.0], bdmg: 3200.0, fling: 26.0, fx: 4.6, shake: 2.3, flash: 0.35, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "he" },
    WeaponSpec { key: "gau2", name: "7.62MM", full: "GAU-2 MINIGUN", kind: WeaponKind::Shell, fov: 3.6, rate: 32.0, spread: 0.0032, speed: 950.0, accel: 0.0, tof: 0.0, mag: 0, reload: 0.0, heat_per: 0.013, blast_r: 2.6, dmg: 170.0, vdmg: [10.0, 0.0, 0.0], bdmg: 0.0, fling: 3.0, fx: 0.1, shake: 0.02, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "m61", name: "20MM", full: "M61 VULCAN", kind: WeaponKind::Shell, fov: 4.0, rate: 18.0, spread: 0.0021, speed: 1030.0, accel: 0.0, tof: 0.0, mag: 0, reload: 0.0, heat_per: 0.024, blast_r: 3.8, dmg: 135.0, vdmg: [50.0, 10.0, 1.0], bdmg: 8.0, fling: 5.0, fx: 0.32, shake: 0.06, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "m102ab", name: "105 AB", full: "M102 HOWITZER · AIRBURST", kind: WeaponKind::Shell, fov: 12.0, rate: 0.3, spread: 0.0003, speed: 520.0, accel: 0.0, tof: 0.0, mag: 1, reload: 4.6, heat_per: 0.0, blast_r: 30.0, dmg: 430.0, vdmg: [280.0, 45.0, 6.0], bdmg: 60.0, fling: 14.0, fx: 2.4, shake: 1.0, flash: 0.2, fixed_gps: false, airburst: 9.0, aa_only: false, blast_tag: "frag" },
    WeaponSpec { key: "gbu38", name: "GBU-38", full: "GBU-38 JDAM · GPS", kind: WeaponKind::Bomb, fov: 9.0, rate: 1.0, spread: 0.0, speed: 300.0, accel: 0.0, tof: 9.0, mag: 2, reload: 20.0, heat_per: 0.0, blast_r: 24.0, dmg: 900.0, vdmg: [1500.0, 1300.0, 1300.0], bdmg: 2400.0, fling: 22.0, fx: 3.6, shake: 1.8, flash: 0.28, fixed_gps: true, airburst: 0.0, aa_only: false, blast_tag: "he" },
    WeaponSpec { key: "gbu31", name: "GBU-31", full: "GBU-31 JDAM 2000 LB · GPS", kind: WeaponKind::Bomb, fov: 12.0, rate: 1.0, spread: 0.0, speed: 300.0, accel: 0.0, tof: 11.0, mag: 1, reload: 36.0, heat_per: 0.0, blast_r: 39.0, dmg: 1200.0, vdmg: [2000.0, 1800.0, 1800.0], bdmg: 4200.0, fling: 28.0, fx: 5.0, shake: 2.8, flash: 0.4, fixed_gps: true, airburst: 0.0, aa_only: false, blast_tag: "he" },
    WeaponSpec { key: "apkws", name: "APKWS", full: "APKWS LASER-GUIDED ROCKETS", kind: WeaponKind::Missile, fov: 7.0, rate: 3.0, spread: 0.0, speed: 650.0, accel: 1400.0, tof: 0.0, mag: 7, reload: 12.0, heat_per: 0.0, blast_r: 8.0, dmg: 320.0, vdmg: [700.0, 340.0, 120.0], bdmg: 180.0, fling: 11.0, fx: 1.3, shake: 0.3, flash: 0.04, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "shaped" },
    WeaponSpec { key: "stinger", name: "STINGER", full: "AIM-92 STINGER · AIR TARGETS ONLY", kind: WeaponKind::Missile, fov: 9.0, rate: 1.0, spread: 0.0, speed: 700.0, accel: 900.0, tof: 0.0, mag: 4, reload: 14.0, heat_per: 0.0, blast_r: 6.0, dmg: 200.0, vdmg: [1700.0, 500.0, 100.0], bdmg: 40.0, fling: 8.0, fx: 1.2, shake: 0.3, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: true, blast_tag: "frag" },
];
// TODO(port): index.html:9624-9932 (Zombie mode starter & mystery box weapons)
// TODO(port): index.html:10040-10292 (WILD experimental weapons)

#[derive(Debug, Clone, Copy)]
pub struct AirframeSpec {
    pub key: &'static str,
    pub name: &'static str,
    pub call: &'static str,
    pub orbit_r: f32,
    pub alt: f32,
    pub alt_min: f32,
    pub alt_max: f32,
    pub speed: f32,
    pub flares: u16,
    pub sam_dmg: f32,
    pub small_arms: bool,
    pub weapons: [&'static str; 5],
    pub unlocks: [(i8, u32); 6],
}

pub const AIRCRAFT: [AirframeSpec; 4] = [
    AirframeSpec {
        key: "ac130u", name: "AC-130U", call: "SPOOKY",
        orbit_r: 900.0, alt: 820.0, alt_min: 600.0, alt_max: 1500.0,
        speed: 35.0, flares: 14, sam_dmg: 34.0, small_arms: false,
        weapons: ["gau12", "bofors", "m102", "m61", "gau2"],
        unlocks: [(0, 0), (4, 6000), (3, 14000), (1, 30000), (2, 50000), (-1, 72000)],
    },
    AirframeSpec {
        key: "ac130j", name: "AC-130J", call: "GHOSTRIDER",
        orbit_r: 1000.0, alt: 950.0, alt_min: 650.0, alt_max: 1600.0,
        speed: 38.0, flares: 18, sam_dmg: 30.0, small_arms: false,
        weapons: ["gau23", "m102", "griffin", "m102ab", "m61"],
        unlocks: [(0, 0), (4, 6000), (1, 14000), (3, 30000), (2, 50000), (-1, 72000)],
    },
    AirframeSpec {
        key: "ah64", name: "AH-64E", call: "WARLORD",
        orbit_r: 430.0, alt: 260.0, alt_min: 140.0, alt_max: 650.0,
        speed: 32.0, flares: 10, sam_dmg: 50.0, small_arms: true,
        weapons: ["m230", "hydra", "hellfire", "apkws", "stinger"],
        unlocks: [(0, 0), (1, 6000), (3, 14000), (4, 30000), (2, 50000), (-1, 72000)],
    },
    AirframeSpec {
        key: "mq9", name: "MQ-9", call: "OVERLORD",
        orbit_r: 1700.0, alt: 2500.0, alt_min: 1300.0, alt_max: 3200.0,
        speed: 45.0, flares: 0, sam_dmg: 100.0, small_arms: false,
        weapons: ["hellfireR", "gbu39", "gbu12", "gbu38", "gbu31"],
        unlocks: [(0, 0), (1, 0), (3, 12000), (2, 28000), (4, 48000), (-1, 70000)],
    },
];

#[inline]
pub fn blast_radius_m(yield_tons: f32) -> f32 {
    43.0 * yield_tons.max(0.0).cbrt()
}

#[inline]
pub fn zoom_fov_deg(weapon_fov_deg: f32, zoom_idx: usize) -> f32 {
    let z = zoom_idx.min(ZOOMS.len() - 1);
    let base = if z == 0 { ZOOM_WIDE_DEG.max(weapon_fov_deg) } else { ZOOM_WIDE_DEG };
    base / ZOOMS[z]
}

pub fn sun_dir() -> glam::Vec3 {
    glam::Vec3::from_array(SUN_RAW).normalize()
}
