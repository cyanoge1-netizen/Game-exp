//! 1:1 port of `BSTATE`, building damage, collapse physics, and rubble state
//! (`assets/index.html:16087-16380`). Zero GPU dependencies.

use crate::maps::{palette_by_key, BuildingLot, MapFull};
use crate::terrain::Terrain;

pub const BSTATE_DIM: usize = 128;
pub const BSTATE_MAX_IDS: usize = 16_380;
pub const FLOOR_HEIGHT_M: f32 = 3.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingKind {
    Building,
    Wall,
}

#[derive(Debug, Clone)]
pub struct BuildingRecord {
    pub id: usize,
    pub kind: BuildingKind,
    pub x0: f32,
    pub z0: f32,
    pub x1: f32,
    pub z1: f32,
    pub y0: f32,
    pub y1: f32,
    pub orig_y1: f32,
    pub roof_h: f32,
    pub max_hp: f32,
    pub hp: f32,
    pub level: u8,
    pub cap: Option<f32>,
    pub cap_target: f32,
    pub char_amt: f32,
    pub jag: f32,
    pub flat: bool,
    pub collapse_v: f32,
    pub in_collapse: bool,
    pub color: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct CollapseEvent {
    pub bld_id: usize,
    pub cx: f32,
    pub cy: f32,
    pub cz: f32,
    pub intensity: f32,
    pub destroyed: bool,
    pub rich_fx: bool,
}

#[derive(Debug, Clone)]
pub struct StructureWorld {
    pub bld: Vec<BuildingRecord>,
    pub collapsing: Vec<usize>,
    pub bstate_rgba: Vec<u8>,
    pub bstate_dirty: bool,
    pub collapse_budget: i32,
}

impl Default for StructureWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl StructureWorld {
    pub fn new() -> Self {
        let mut bstate_rgba = vec![0u8; BSTATE_DIM * BSTATE_DIM * 4];
        for i in 0..(BSTATE_DIM * BSTATE_DIM) {
            bstate_rgba[i * 4] = 255;
            bstate_rgba[i * 4 + 1] = 0;
            bstate_rgba[i * 4 + 2] = 0;
            bstate_rgba[i * 4 + 3] = 255;
        }
        Self {
            bld: Vec::new(),
            collapsing: Vec::new(),
            bstate_rgba,
            bstate_dirty: true,
            collapse_budget: 3,
        }
    }

    pub fn load_lots(&mut self, map: &MapFull, lots: &[BuildingLot], terrain: &Terrain) {
        self.bld.clear();
        self.collapsing.clear();
        for i in 0..(BSTATE_DIM * BSTATE_DIM) {
            self.bstate_rgba[i * 4] = 255;
            self.bstate_rgba[i * 4 + 1] = 0;
            self.bstate_rgba[i * 4 + 2] = 0;
            self.bstate_rgba[i * 4 + 3] = 255;
        }
        let pal = palette_by_key(map.pal);
        for lot in lots {
            if self.bld.len() >= BSTATE_MAX_IDS {
                break;
            }
            let cx = (lot.x0 + lot.x1) * 0.5;
            let cz = (lot.z0 + lot.z1) * 0.5;
            let y0 = terrain.ground_h(cx, cz);
            let h = lot.floors as f32 * FLOOR_HEIGHT_M;
            let area = (lot.x1 - lot.x0) * (lot.z1 - lot.z0);
            let max_hp = (180.0 + area * 0.9 + h * 18.0).clamp(220.0, 2600.0);
            let id = self.bld.len() + 1;
            self.bld.push(BuildingRecord {
                id,
                kind: BuildingKind::Building,
                x0: lot.x0,
                z0: lot.z0,
                x1: lot.x1,
                z1: lot.z1,
                y0,
                y1: y0 + h,
                orig_y1: y0 + h,
                roof_h: h,
                max_hp,
                hp: max_hp,
                level: 0,
                cap: None,
                cap_target: 0.0,
                char_amt: 0.0,
                jag: 0.0,
                flat: false,
                collapse_v: 0.0,
                in_collapse: false,
                color: pal.plaster[lot.color_idx as usize % pal.plaster.len()],
            });
        }
        self.bstate_dirty = true;
    }

    pub fn write_bstate(&mut self, idx: usize) {
        let b = &self.bld[idx];
        let off = b.id * 4;
        if off + 3 >= self.bstate_rgba.len() {
            return;
        }
        self.bstate_rgba[off] = match b.cap {
            None => 255,
            Some(c) => (c / 0.25).round().clamp(0.0, 254.0) as u8,
        };
        self.bstate_rgba[off + 1] = (b.char_amt * 255.0).round().clamp(0.0, 255.0) as u8;
        self.bstate_rgba[off + 2] = (b.jag * 255.0).round().clamp(0.0, 255.0) as u8;
        self.bstate_rgba[off + 3] = 255;
        self.bstate_dirty = true;
    }

    pub fn reset(&mut self) {
        let len = self.bld.len();
        for idx in 0..len {
            let needs_write = self.bld[idx].level > 0 || self.bld[idx].cap.is_some() || self.bld[idx].char_amt > 0.0;
            {
                let b = &mut self.bld[idx];
                b.cap = None;
                b.cap_target = 0.0;
                b.char_amt = 0.0;
                b.jag = 0.0;
                b.level = 0;
                b.hp = b.max_hp;
                b.flat = false;
                b.y1 = b.orig_y1;
                b.collapse_v = 0.0;
                b.in_collapse = false;
            }
            if needs_write {
                self.write_bstate(idx);
            }
        }
        self.collapsing.clear();
    }

    /// Radial splash damage across buildings (matches `damageBuildings`, index.html:16152).
    pub fn damage_radius(&mut self, x: f32, y: f32, z: f32, r: f32, dmg: f32, events: &mut Vec<CollapseEvent>) {
        if dmg <= 0.0 || r <= 0.0 {
            return;
        }
        for idx in 0..self.bld.len() {
            let b = &self.bld[idx];
            if b.level >= 3 {
                continue;
            }
            let dx = (b.x0 - x).max(0.0).max(x - b.x1);
            let dz = (b.z0 - z).max(0.0).max(z - b.z1);
            if dx > r || dz > r {
                continue;
            }
            let dy = (y - b.y1 - 0.5).max(0.0);
            let d = (dx * dx + dz * dz + dy * dy).sqrt();
            if d < r {
                let falloff = (1.0 - d / r) * if d < 0.6 { 1.35 } else { 1.0 };
                self.damage_one(idx, dmg * falloff, events);
            }
        }
    }

    /// Single-building damage progression (matches `damageBuilding`, index.html:16166).
    pub fn damage_one(&mut self, idx: usize, dmg: f32, events: &mut Vec<CollapseEvent>) {
        if self.bld[idx].level >= 3 {
            return;
        }
        let next_lvl = {
            let b = &mut self.bld[idx];
            b.hp -= dmg;
            let f = b.hp / b.max_hp;
            match b.kind {
                BuildingKind::Wall => if f > 0.0 { 0 } else { 3 },
                BuildingKind::Building => {
                    if f > 0.66 { 0 } else if f > 0.33 { 1 } else if f > 0.0 { 2 } else { 3 }
                }
            }
        };
        if next_lvl <= self.bld[idx].level {
            return;
        }
        let from = self.bld[idx].level;
        let b = &mut self.bld[idx];
        b.level = next_lvl;
        let cx = (b.x0 + b.x1) * 0.5;
        let cz = (b.z0 + b.z1) * 0.5;

        if b.kind == BuildingKind::Building && next_lvl >= 1 && from < 1 {
            b.char_amt = 0.3;
        }
        let mut trigger_intensity = 0.0_f32;
        if next_lvl == 2 {
            // Mid-collapse to ~48% height snapped to floor increments.
            let target = (((b.roof_h * 0.48) / FLOOR_HEIGHT_M).round() * FLOOR_HEIGHT_M - 0.2).max(3.0);
            b.cap_target = target;
            b.jag = 0.0;
            b.char_amt = 0.55;
            trigger_intensity = 0.65;
        } else if next_lvl == 3 {
            b.cap_target = 0.0;
            b.jag = 0.0;
            b.char_amt = if b.kind == BuildingKind::Wall { 0.35 } else { 0.8 };
            trigger_intensity = if b.kind == BuildingKind::Wall { 0.35 } else { 1.0 };
        }

        if trigger_intensity > 0.0 {
            if b.cap.is_none() {
                b.cap = Some(b.roof_h);
            }
            if !b.in_collapse {
                b.in_collapse = true;
                self.collapsing.push(idx);
            }
            b.y1 = b.y0 + if b.cap_target > 0.0 {
                b.cap_target + 1.2
            } else if b.kind == BuildingKind::Wall {
                0.6
            } else {
                (b.roof_h * 0.18).max(1.4)
            };
            if b.y1 - b.y0 < 2.2 {
                b.flat = true;
            }
            let rich_fx = self.collapse_budget > 0;
            self.collapse_budget -= 1;
            events.push(CollapseEvent {
                bld_id: b.id,
                cx,
                cy: b.y0 + b.roof_h * 0.5,
                cz,
                intensity: trigger_intensity,
                destroyed: next_lvl == 3,
                rich_fx,
            });
        }
        self.write_bstate(idx);
    }

    /// Advance active collapses (matches `updateStructures`, index.html:16334).
    pub fn step(&mut self, dt: f32) {
        self.collapse_budget = 3;
        let mut i = self.collapsing.len();
        while i > 0 {
            i -= 1;
            let idx = self.collapsing[i];
            let done = {
                let b = &mut self.bld[idx];
                b.collapse_v = (if b.collapse_v > 0.0 { b.collapse_v } else { 2.0 }) + dt * 14.0;
                let cur = b.cap.unwrap_or(b.roof_h);
                let next = (cur - b.collapse_v * dt).max(b.cap_target);
                b.cap = Some(next);
                if next <= b.cap_target + 1e-3 {
                    b.in_collapse = false;
                    b.collapse_v = 0.0;
                    true
                } else {
                    false
                }
            };
            if done {
                self.collapsing.swap_remove(i);
            }
            self.write_bstate(idx);
        }
    }

    pub fn point_in_box(&self, x: f32, y: f32, z: f32) -> Option<usize> {
        for (i, b) in self.bld.iter().enumerate() {
            if !b.flat && x >= b.x0 && x <= b.x1 && z >= b.z0 && z <= b.z1 && y >= b.y0 && y <= b.y1 {
                return Some(i);
            }
        }
        None
    }

    pub fn surface_height_at(&self, x: f32, z: f32, ground: f32) -> f32 {
        let mut h = ground;
        for b in &self.bld {
            if !b.flat && x >= b.x0 && x <= b.x1 && z >= b.z0 && z <= b.z1 {
                h = h.max(b.y1);
            }
        }
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::MAPS;
    use crate::maps::{generate_lots, MAPS_FULL};

    #[test]
    fn building_collapse_updates_bstate_and_flattens() {
        let t = Terrain::new(MAPS[0]);
        let lots = generate_lots(&MAPS_FULL[0]);
        let mut sw = StructureWorld::new();
        sw.load_lots(&MAPS_FULL[0], &lots, &t);
        assert!(!sw.bld.is_empty());

        let mut events = Vec::new();
        sw.damage_one(0, 50_000.0, &mut events);
        assert_eq!(sw.bld[0].level, 3);
        assert!(sw.bld[0].in_collapse);
        assert_eq!(events.len(), 1);

        for _ in 0..120 {
            sw.step(1.0 / 60.0);
        }
        assert!(sw.collapsing.is_empty());
        assert_eq!(sw.bstate_rgba[sw.bld[0].id * 4], 0);
    }
}
