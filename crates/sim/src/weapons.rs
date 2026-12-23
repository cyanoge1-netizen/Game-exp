//! 1:1 port of Custom Armory munitions, yield sliders, unlock ladder, and per-weapon
//! cooldown/heat/reload/overheat state (`index.html:10298-10462, 19494-19514`).

use crate::constants::{blast_radius_m, AirframeSpec, DiffSpec, WeaponKind, YIELD_MAX_T, YIELD_MIN_T};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BombStyle {
    He,
    Thermo,
    Cluster,
    Nuke,
}

#[derive(Debug, Clone, Copy)]
pub struct MunitionSpec {
    pub key: &'static str,
    pub name: &'static str,
    pub full: &'static str,
    pub yield_t: f32,
    pub style: BombStyle,
}

pub const MUNITIONS: [MunitionSpec; 6] = [
    MunitionSpec { key: "mk82", name: "MK-82", full: "MK-82 500 LB BOMB", yield_t: 0.09, style: BombStyle::He },
    MunitionSpec { key: "mk84", name: "MK-84", full: "MK-84 2000 LB BOMB", yield_t: 0.43, style: BombStyle::He },
    MunitionSpec { key: "blu118", name: "BLU-118", full: "BLU-118 THERMOBARIC", yield_t: 0.30, style: BombStyle::Thermo },
    MunitionSpec { key: "cbu97", name: "CBU-97", full: "CBU-97 CLUSTER BOMB", yield_t: 0.30, style: BombStyle::Cluster },
    MunitionSpec { key: "moab", name: "GBU-43", full: "GBU-43 MOAB", yield_t: 11.0, style: BombStyle::He },
    MunitionSpec { key: "nuke", name: "W80", full: "W80 NUCLEAR WARHEAD", yield_t: 5000.0, style: BombStyle::Nuke },
];

#[derive(Debug, Clone)]
pub struct ArmoryConfig {
    pub munition_idx: usize,
    pub yield_t: f32,
    pub gps_guided: bool,
    pub count: u16,
}

impl Default for ArmoryConfig {
    fn default() -> Self {
        Self { munition_idx: 1, yield_t: 0.43, gps_guided: false, count: 2 }
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeWeapon {
    pub name: String,
    pub full: String,
    pub kind: WeaponKind,
    pub style: BombStyle,
    pub fov: f32,
    pub rate: f32,
    pub tof: f32,
    pub speed: f32,
    pub mag: u16,
    pub reload: f32,
    pub heat_per: f32,
    pub blast_r: f32,
    pub dmg: f32,
    pub vdmg: [f32; 3],
    pub bdmg: f32,
    pub fx: f32,
    pub shake: f32,
    pub flash: f32,
    pub fixed_gps: bool,
    pub custom: bool,
}

pub fn yield_to_slider(y: f32) -> i32 {
    (1000.0 * (y.max(YIELD_MIN_T) / YIELD_MIN_T).ln() / (YIELD_MAX_T / YIELD_MIN_T).ln()).round() as i32
}

pub fn slider_to_yield(p: f32) -> f32 {
    let y = YIELD_MIN_T * (YIELD_MAX_T / YIELD_MIN_T).powf(p / 1000.0);
    if y < 1.0 {
        (y * 100.0).round() / 100.0
    } else if y < 100.0 {
        (y * 10.0).round() / 10.0
    } else {
        y.round()
    }
}

pub fn fmt_yield(y: f32) -> String {
    if y >= 1000.0 {
        let kt = y / 1000.0;
        if y >= 10_000.0 { format!("{kt:.0} KT") } else { format!("{kt:.1} KT") }
    } else if y >= 1.0 {
        if y >= 10.0 { format!("{y:.0} T") } else { format!("{y:.1} T") }
    } else {
        format!("{} LB", (y * 2204.0).round() as u32)
    }
}

pub fn make_custom_weapon(cfg: &ArmoryConfig) -> RuntimeWeapon {
    let m = &MUNITIONS[cfg.munition_idx.min(MUNITIONS.len() - 1)];
    let y = cfg.yield_t.clamp(YIELD_MIN_T, YIELD_MAX_T);
    let r = blast_radius_m(y);
    let k = (y / 0.4).cbrt();
    let mut style = m.style;
    if y >= 400.0 && style != BombStyle::Cluster {
        style = BombStyle::Nuke;
    }
    if style == BombStyle::Nuke && y < 60.0 {
        style = BombStyle::He;
    }
    RuntimeWeapon {
        name: m.name.to_string(),
        full: format!("{} · {}{}", m.full, fmt_yield(y), if cfg.gps_guided { " · GPS" } else { " · LASER" }),
        kind: WeaponKind::Bomb,
        style,
        fov: (9.0 + r * 0.055).clamp(9.0, 58.0),
        rate: 1.0,
        tof: (8.0 + r * 0.004).clamp(8.0, 13.0) + if cfg.gps_guided { -1.5 } else { 0.0 },
        speed: 300.0,
        mag: cfg.count.max(1),
        reload: (16.0 + y.sqrt() * 7.0).clamp(18.0, 90.0),
        heat_per: 0.0,
        blast_r: r,
        dmg: 2400.0,
        vdmg: [3200.0, 2800.0, 2800.0].map(|v| v * k.clamp(0.6, 3.0)),
        bdmg: 3200.0 * k.clamp(0.55, 3.0) * if style == BombStyle::Thermo { 0.8 } else { 1.0 },
        fx: (r / 8.5).clamp(1.4, 5.2),
        shake: (r / 12.0).clamp(1.5, 7.0),
        flash: (r / 80.0).clamp(0.35, 1.0),
        fixed_gps: cfg.gps_guided,
        custom: true,
    }
}

#[derive(Debug, Clone)]
pub struct WeaponState {
    pub cool: f32,
    pub ammo: u16,
    pub reload: f32,
    pub heat: f32,
    pub overheat: f32,
}

impl WeaponState {
    pub fn new(mag: u16) -> Self {
        Self { cool: 0.0, ammo: mag, reload: 0.0, heat: 0.0, overheat: 0.0 }
    }

    pub fn tick(&mut self, dt: f32, mag: u16, is_active_firing: bool) {
        let floor = if is_active_firing { -0.06 } else { 0.0 };
        self.cool = (self.cool - dt).max(floor);
        if self.reload > 0.0 {
            self.reload -= dt;
            if self.reload <= 0.0 {
                self.reload = 0.0;
                self.ammo = mag;
            }
        }
        if self.overheat > 0.0 {
            self.overheat -= dt;
            if self.overheat <= 0.0 {
                self.overheat = 0.0;
                self.heat = 0.35;
            }
        }
        if !(is_active_firing && mag == 0) {
            self.heat = (self.heat - dt * 0.32).max(0.0);
        }
    }
}

pub fn unlock_need(ac: &AirframeSpec, diff: &DiffSpec, slot: i8) -> u32 {
    for &(s, at) in &ac.unlocks {
        if s == slot {
            return (at as f32 * diff.enemy_max).round() as u32;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::{AIRCRAFT, DIFFS};

    #[test]
    fn custom_nuke_promotes_and_clamps() {
        let w = make_custom_weapon(&ArmoryConfig { munition_idx: 1, yield_t: 5000.0, gps_guided: true, count: 1 });
        assert_eq!(w.style, BombStyle::Nuke);
        assert!(w.blast_r > 700.0);
        assert_eq!(w.reload, 90.0);
    }

    #[test]
    fn unlock_scaling_matches_difficulty() {
        assert_eq!(unlock_need(&AIRCRAFT[0], &DIFFS[0], 4), 4500);
        assert_eq!(unlock_need(&AIRCRAFT[0], &DIFFS[2], -1), 90_000);
    }
}
