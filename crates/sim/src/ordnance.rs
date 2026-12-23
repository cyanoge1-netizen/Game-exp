//! Full native `WPN` registry: 18 airframe weapons + 8 Zombie-mode starters/specials +
//! 27 Mystery Box `GUNS` (`assets/index.html:9211-9815`). Airframe slots are resolved
//! by key through the `AIRCRAFT` table, never by indexing `WEAPONS_CORE` directly.

use crate::constants::{AirframeSpec, WeaponKind, WeaponSpec, WEAPONS_CORE};

pub const LOADOUT_SLOTS: usize = 5;

/// Zombie-mode starter/special ordnance declared in the second `Object.assign(WPN, ...)`
/// (`assets/index.html:9625-9770`).
pub const ZOMBIE_WPN: [WeaponSpec; 8] = [
    WeaponSpec { key: "m240", name: "M240", full: "M240 7.62 LIGHT MG", kind: WeaponKind::Shell, fov: 3.6, rate: 7.0, spread: 0.0012, speed: 900.0, accel: 0.0, tof: 0.0, mag: 0, reload: 0.0, heat_per: 0.034, blast_r: 1.1, dmg: 75.0, vdmg: [4.0, 0.0, 0.0], bdmg: 0.0, fling: 2.0, fx: 0.08, shake: 0.01, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "m2", name: ".50 CAL", full: "M2 BROWNING HMG", kind: WeaponKind::Shell, fov: 3.8, rate: 4.5, spread: 0.001, speed: 880.0, accel: 0.0, tof: 0.0, mag: 0, reload: 0.0, heat_per: 0.05, blast_r: 1.6, dmg: 115.0, vdmg: [14.0, 2.0, 0.0], bdmg: 2.0, fling: 3.0, fx: 0.14, shake: 0.03, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "mk19", name: "MK19", full: "MK19 40MM GRENADE LAUNCHER", kind: WeaponKind::Shell, fov: 6.0, rate: 1.8, spread: 0.0011, speed: 220.0, accel: 0.0, tof: 0.0, mag: 6, reload: 4.5, heat_per: 0.0, blast_r: 3.4, dmg: 110.0, vdmg: [60.0, 20.0, 5.0], bdmg: 30.0, fling: 7.0, fx: 0.7, shake: 0.15, flash: 0.02, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "frag" },
    WeaponSpec { key: "flaregun", name: "FLARE GUN", full: "M8 SIGNAL PISTOL — IT IS NOT A WEAPON", kind: WeaponKind::Shell, fov: 6.0, rate: 1.1, spread: 0.004, speed: 200.0, accel: 0.0, tof: 0.0, mag: 4, reload: 3.4, heat_per: 0.0, blast_r: 3.0, dmg: 110.0, vdmg: [0.0, 0.0, 0.0], bdmg: 0.0, fling: 2.0, fx: 0.5, shake: 0.02, flash: 0.35, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "he" },
    WeaponSpec { key: "spud", name: "SPUD CANNON", full: "PVC POTATO CANNON, HOME-MADE", kind: WeaponKind::Shell, fov: 6.0, rate: 0.7, spread: 0.007, speed: 150.0, accel: 0.0, tof: 0.0, mag: 1, reload: 2.6, heat_per: 0.0, blast_r: 2.2, dmg: 280.0, vdmg: [2.0, 0.0, 0.0], bdmg: 1.0, fling: 9.0, fx: 0.3, shake: 0.02, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "garand", name: "M1 GARAND", full: "M1 GARAND, LEANED OUT THE DOOR", kind: WeaponKind::Shell, fov: 3.4, rate: 2.4, spread: 0.0005, speed: 850.0, accel: 0.0, tof: 0.0, mag: 8, reload: 3.0, heat_per: 0.0, blast_r: 1.2, dmg: 300.0, vdmg: [3.0, 0.0, 0.0], bdmg: 0.0, fling: 2.0, fx: 0.06, shake: 0.01, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "twin134", name: "TWIN M134", full: "TWIN M134 MINIGUNS", kind: WeaponKind::Shell, fov: 3.6, rate: 56.0, spread: 0.002, speed: 950.0, accel: 0.0, tof: 0.0, mag: 0, reload: 0.0, heat_per: 0.007, blast_r: 2.6, dmg: 170.0, vdmg: [10.0, 0.0, 0.0], bdmg: 0.0, fling: 3.0, fx: 0.1, shake: 0.02, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "tb105", name: "TB-105", full: "105MM THERMOBARIC ROUND", kind: WeaponKind::Shell, fov: 14.0, rate: 0.3, spread: 0.0003, speed: 520.0, accel: 0.0, tof: 0.0, mag: 1, reload: 5.2, heat_per: 0.0, blast_r: 34.0, dmg: 800.0, vdmg: [900.0, 600.0, 700.0], bdmg: 650.0, fling: 22.0, fx: 3.8, shake: 1.5, flash: 0.3, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "thermo" },
];

/// All 27 `GUNS` built from `GUN_CLASS` + per-gun overrides (`assets/index.html:9815-9933`).
pub const ARMOURY_GUNS: [WeaponSpec; 27] = [
    // Grenade launchers (class `gl`: kind shell, fov 6, vdmg [60,20,5], bdmg 30, fx .7, shake .12, flash .02)
    WeaponSpec { key: "m79", name: "M79 THUMPER", full: "M79 GRENADE LAUNCHER · 40MM · 1961", kind: WeaponKind::Shell, fov: 6.0, rate: 0.8, spread: 0.0016, speed: 200.0, accel: 0.0, tof: 0.0, mag: 1, reload: 2.6, heat_per: 0.0, blast_r: 4.2, dmg: 230.0, vdmg: [60.0, 20.0, 5.0], bdmg: 30.0, fling: 8.0, fx: 0.7, shake: 0.12, flash: 0.02, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "frag" },
    WeaponSpec { key: "m203", name: "M203", full: "M203 UNDER-BARREL LAUNCHER · 40MM · 1969", kind: WeaponKind::Shell, fov: 6.0, rate: 0.8, spread: 0.0016, speed: 200.0, accel: 0.0, tof: 0.0, mag: 1, reload: 2.4, heat_per: 0.0, blast_r: 4.2, dmg: 220.0, vdmg: [60.0, 20.0, 5.0], bdmg: 30.0, fling: 8.0, fx: 0.7, shake: 0.12, flash: 0.02, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "frag" },
    WeaponSpec { key: "gp25", name: "GP-25", full: "GP-25 KOSTYOR · 40MM CASELESS · 1978", kind: WeaponKind::Shell, fov: 6.0, rate: 0.85, spread: 0.0016, speed: 200.0, accel: 0.0, tof: 0.0, mag: 1, reload: 2.4, heat_per: 0.0, blast_r: 4.2, dmg: 215.0, vdmg: [60.0, 20.0, 5.0], bdmg: 30.0, fling: 8.0, fx: 0.7, shake: 0.12, flash: 0.02, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "frag" },
    WeaponSpec { key: "knee", name: "TYPE 89 KNEE MORTAR", full: "TYPE 89 GRENADE DISCHARGER · 50MM · 1929", kind: WeaponKind::Shell, fov: 6.0, rate: 0.6, spread: 0.0016, speed: 150.0, accel: 0.0, tof: 0.0, mag: 1, reload: 3.0, heat_per: 0.0, blast_r: 5.0, dmg: 260.0, vdmg: [60.0, 20.0, 5.0], bdmg: 30.0, fling: 8.0, fx: 0.7, shake: 0.12, flash: 0.02, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "frag" },
    WeaponSpec { key: "chinalake", name: "CHINA LAKE", full: "CHINA LAKE PUMP-ACTION LAUNCHER · 40MM · 1968", kind: WeaponKind::Shell, fov: 6.0, rate: 1.3, spread: 0.0016, speed: 200.0, accel: 0.0, tof: 0.0, mag: 4, reload: 4.5, heat_per: 0.0, blast_r: 4.2, dmg: 225.0, vdmg: [60.0, 20.0, 5.0], bdmg: 30.0, fling: 8.0, fx: 0.7, shake: 0.12, flash: 0.02, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "frag" },
    WeaponSpec { key: "m32", name: "M32 MGL", full: "M32 SIX-SHOT GRENADE LAUNCHER · 40MM · 2005", kind: WeaponKind::Shell, fov: 6.0, rate: 2.2, spread: 0.0016, speed: 200.0, accel: 0.0, tof: 0.0, mag: 6, reload: 5.5, heat_per: 0.0, blast_r: 4.2, dmg: 220.0, vdmg: [60.0, 20.0, 5.0], bdmg: 30.0, fling: 8.0, fx: 0.7, shake: 0.12, flash: 0.02, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "frag" },
    // Rocket launchers and recoilless rifles (class `launcher`: kind rocket, fov 7, vdmg [380,160,60], bdmg 160, fx 1.7, shake .35, flash .05)
    WeaponSpec { key: "bazooka", name: "BAZOOKA", full: "M1A1 BAZOOKA · 2.36 IN · 1943", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.5, spread: 0.0016, speed: 170.0, accel: 0.0, tof: 0.0, mag: 1, reload: 4.5, heat_per: 0.0, blast_r: 7.5, dmg: 600.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "panzerfaust", name: "PANZERFAUST", full: "PANZERFAUST 60 · 1944", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.5, spread: 0.0016, speed: 150.0, accel: 0.0, tof: 0.0, mag: 1, reload: 4.0, heat_per: 0.0, blast_r: 8.0, dmg: 650.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "piat", name: "PIAT", full: "PIAT · 1942", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.4, spread: 0.0016, speed: 140.0, accel: 0.0, tof: 0.0, mag: 1, reload: 5.0, heat_per: 0.0, blast_r: 7.5, dmg: 560.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "rpg2", name: "RPG-2", full: "RPG-2 · 82MM · 1949", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.45, spread: 0.0016, speed: 160.0, accel: 0.0, tof: 0.0, mag: 1, reload: 4.6, heat_per: 0.0, blast_r: 7.5, dmg: 600.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "law", name: "M72 LAW", full: "M72 LAW · 66MM · 1963", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.5, spread: 0.0016, speed: 220.0, accel: 0.0, tof: 0.0, mag: 1, reload: 3.6, heat_per: 0.0, blast_r: 7.5, dmg: 600.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "pschreck", name: "PANZERSCHRECK", full: "PANZERSCHRECK · 88MM · 1943", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.45, spread: 0.0016, speed: 220.0, accel: 0.0, tof: 0.0, mag: 1, reload: 4.6, heat_per: 0.0, blast_r: 8.5, dmg: 700.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "superbaz", name: "SUPER BAZOOKA", full: "M20 SUPER BAZOOKA · 3.5 IN · 1950", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.45, spread: 0.0016, speed: 220.0, accel: 0.0, tof: 0.0, mag: 1, reload: 4.4, heat_per: 0.0, blast_r: 8.5, dmg: 720.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "rpg7", name: "RPG-7", full: "RPG-7 · 85MM · 1961", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.45, spread: 0.0016, speed: 220.0, accel: 0.0, tof: 0.0, mag: 1, reload: 4.2, heat_per: 0.0, blast_r: 8.5, dmg: 700.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "m67", name: "M67 RECOILLESS", full: "M67 RECOILLESS RIFLE · 90MM · 1959", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.4, spread: 0.0016, speed: 300.0, accel: 0.0, tof: 0.0, mag: 1, reload: 5.5, heat_per: 0.0, blast_r: 9.5, dmg: 800.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "at4", name: "AT4", full: "AT4 · 84MM · 1987", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.5, spread: 0.0016, speed: 220.0, accel: 0.0, tof: 0.0, mag: 1, reload: 4.0, heat_per: 0.0, blast_r: 8.5, dmg: 720.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "smaw", name: "SMAW", full: "MK 153 SMAW · 83MM · 1984", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.5, spread: 0.0016, speed: 220.0, accel: 0.0, tof: 0.0, mag: 1, reload: 4.2, heat_per: 0.0, blast_r: 9.0, dmg: 760.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "rpg29", name: "RPG-29", full: "RPG-29 VAMPIR · 105MM · 1989", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.4, spread: 0.0016, speed: 220.0, accel: 0.0, tof: 0.0, mag: 1, reload: 5.0, heat_per: 0.0, blast_r: 10.0, dmg: 850.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "carlg", name: "CARL GUSTAF", full: "CARL GUSTAF M4 · 84MM · 2014", kind: WeaponKind::Rocket, fov: 7.0, rate: 0.6, spread: 0.0016, speed: 220.0, accel: 0.0, tof: 0.0, mag: 1, reload: 3.6, heat_per: 0.0, blast_r: 9.0, dmg: 760.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    WeaponSpec { key: "salvo", name: "ROCKET POD", full: "LAU-68 ROCKET POD · SEVEN 70MM ROCKETS", kind: WeaponKind::Rocket, fov: 7.0, rate: 5.0, spread: 0.004, speed: 320.0, accel: 0.0, tof: 0.0, mag: 7, reload: 7.0, heat_per: 0.0, blast_r: 7.0, dmg: 420.0, vdmg: [380.0, 160.0, 60.0], bdmg: 160.0, fling: 14.0, fx: 1.7, shake: 0.35, flash: 0.05, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "rocket" },
    // Sniper rifles (class `sniper`: fov 3, spread .00005, speed 900, r 1.1, fling 6, fx .08, shake .02)
    WeaponSpec { key: "moisin_pu", name: "MOSIN PU", full: "MOSIN-NAGANT PU SNIPER · 7.62X54R · 1942", kind: WeaponKind::Shell, fov: 3.0, rate: 0.8, spread: 0.00005, speed: 900.0, accel: 0.0, tof: 0.0, mag: 5, reload: 3.8, heat_per: 0.0, blast_r: 1.1, dmg: 700.0, vdmg: [4.0, 0.0, 0.0], bdmg: 0.0, fling: 6.0, fx: 0.08, shake: 0.02, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "k98zf", name: "KAR98K SCOPED", full: "KAR98K ZF39 SNIPER · 7.92MM · 1939", kind: WeaponKind::Shell, fov: 3.0, rate: 0.8, spread: 0.00005, speed: 900.0, accel: 0.0, tof: 0.0, mag: 5, reload: 3.6, heat_per: 0.0, blast_r: 1.1, dmg: 700.0, vdmg: [4.0, 0.0, 0.0], bdmg: 0.0, fling: 6.0, fx: 0.08, shake: 0.02, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "svd", name: "DRAGUNOV SVD", full: "DRAGUNOV SVD · 7.62X54R · 1963", kind: WeaponKind::Shell, fov: 3.0, rate: 1.6, spread: 0.00005, speed: 900.0, accel: 0.0, tof: 0.0, mag: 10, reload: 3.2, heat_per: 0.0, blast_r: 1.1, dmg: 600.0, vdmg: [4.0, 0.0, 0.0], bdmg: 0.0, fling: 6.0, fx: 0.08, shake: 0.02, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "m24", name: "M24 SWS", full: "M24 SNIPER WEAPON SYSTEM · 7.62 NATO · 1988", kind: WeaponKind::Shell, fov: 3.0, rate: 0.85, spread: 0.00005, speed: 900.0, accel: 0.0, tof: 0.0, mag: 5, reload: 3.6, heat_per: 0.0, blast_r: 1.1, dmg: 760.0, vdmg: [4.0, 0.0, 0.0], bdmg: 0.0, fling: 6.0, fx: 0.08, shake: 0.02, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "awm", name: "AWM", full: "ACCURACY INTERNATIONAL AWM · .338 LAPUA · 1996", kind: WeaponKind::Shell, fov: 3.0, rate: 0.75, spread: 0.00005, speed: 900.0, accel: 0.0, tof: 0.0, mag: 5, reload: 3.8, heat_per: 0.0, blast_r: 1.1, dmg: 1000.0, vdmg: [4.0, 0.0, 0.0], bdmg: 0.0, fling: 6.0, fx: 0.08, shake: 0.02, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "m200", name: "CHEYTAC M200", full: "CHEYTAC M200 INTERVENTION · .408 · 2001", kind: WeaponKind::Shell, fov: 3.0, rate: 0.7, spread: 0.00005, speed: 900.0, accel: 0.0, tof: 0.0, mag: 7, reload: 4.0, heat_per: 0.0, blast_r: 1.1, dmg: 1150.0, vdmg: [4.0, 0.0, 0.0], bdmg: 0.0, fling: 6.0, fx: 0.08, shake: 0.02, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
    WeaponSpec { key: "barrett", name: "BARRETT M82", full: "BARRETT M82A1 · .50 BMG · 1982", kind: WeaponKind::Shell, fov: 3.0, rate: 1.2, spread: 0.00005, speed: 900.0, accel: 0.0, tof: 0.0, mag: 10, reload: 4.2, heat_per: 0.0, blast_r: 1.3, dmg: 1500.0, vdmg: [80.0, 10.0, 0.0], bdmg: 0.0, fling: 6.0, fx: 0.08, shake: 0.02, flash: 0.0, fixed_gps: false, airburst: 0.0, aa_only: false, blast_tag: "ap" },
];

pub const TOTAL_WEAPONS: usize = 18 + 8 + 27;

/// Resolve any key from the JS `WPN` object (airframe, Zombie starter, or Armoury gun).
pub fn weapon_by_key(key: &str) -> Option<&'static WeaponSpec> {
    WEAPONS_CORE
        .iter()
        .chain(ZOMBIE_WPN.iter())
        .chain(ARMOURY_GUNS.iter())
        .find(|w| w.key == key)
}

/// Resolve the active player weapon through the selected airframe's slot list.
/// Falls back to the first slot if the index is out of range.
pub fn loadout_weapon(ac: &AirframeSpec, slot: usize) -> &'static WeaponSpec {
    let key = ac.weapons[slot.min(ac.weapons.len() - 1)];
    weapon_by_key(key).unwrap_or(&WEAPONS_CORE[0])
}

/// All five slot weapons for an airframe, in JS `AIRCRAFT[].weapons` order.
pub fn loadout_for(ac: &AirframeSpec) -> [&'static WeaponSpec; LOADOUT_SLOTS] {
    std::array::from_fn(|i| loadout_weapon(ac, i))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::AIRCRAFT;

    #[test]
    fn registry_matches_js_wpn_count_and_is_unique() {
        assert_eq!(WEAPONS_CORE.len(), 18);
        assert_eq!(ZOMBIE_WPN.len(), 8);
        assert_eq!(ARMOURY_GUNS.len(), 27);
        let mut keys: Vec<&str> = WEAPONS_CORE
            .iter()
            .chain(ZOMBIE_WPN.iter())
            .chain(ARMOURY_GUNS.iter())
            .map(|w| w.key)
            .collect();
        let n = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), n);
        assert_eq!(n, TOTAL_WEAPONS);
    }

    #[test]
    fn every_airframe_slot_resolves_to_its_own_weapon() {
        for ac in &AIRCRAFT {
            let load = loadout_for(ac);
            for (i, key) in ac.weapons.iter().enumerate() {
                assert_eq!(load[i].key, *key, "{} slot {i}", ac.key);
            }
        }
        // The old indexing bug would have given AC-130U slot 1 Bofors as "40MM" but
        // AC-130J slot 1 is the 105mm, and AH-64 slot 1 is Hydra rather than Bofors.
        assert_eq!(loadout_weapon(&AIRCRAFT[1], 1).key, "m102");
        assert_eq!(loadout_weapon(&AIRCRAFT[2], 1).key, "hydra");
    }

    #[test]
    fn armory_overrides_match_js() {
        let m67 = weapon_by_key("m67").unwrap();
        assert_eq!(m67.blast_r, 9.5);
        assert_eq!(m67.speed, 300.0);
        let barrett = weapon_by_key("barrett").unwrap();
        assert_eq!(barrett.vdmg, [80.0, 10.0, 0.0]);
        assert_eq!(barrett.dmg, 1500.0);
    }
}
