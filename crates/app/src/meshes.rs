//! High-detail procedural mesh builder matching `crates/app/src/shaders/lit.vert` verbatim:
//! loc 0: vec3  a_pos
//! loc 1: vec3  a_nrm
//! loc 2: vec3  a_col
//! loc 3: float a_heat
//! loc 4: float a_bid

use spectre_sim::constants::SEA_Y;
use spectre_sim::entities::{EnemyHelo, Human, Team, Vehicle, VehicleKind};
use spectre_sim::fx::{Particle, ShockRing, TracerStreak};
use spectre_sim::maps::{palette_by_key, MapFull};
use spectre_sim::structures::{BuildingKind, BuildingRecord, StructureWorld};
use spectre_sim::terrain::Terrain;

pub const VERTEX_FLOATS: usize = 11;

#[derive(Default)]
pub struct MeshData {
    pub verts: Vec<f32>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn clear(&mut self) {
        self.verts.clear();
        self.indices.clear();
    }

    pub fn push_vert(&mut self, pos: [f32; 3], norm: [f32; 3], col: [f32; 3], heat: f32, bid: f32) -> u32 {
        let idx = (self.verts.len() / VERTEX_FLOATS) as u32;
        self.verts.extend_from_slice(&pos);
        self.verts.extend_from_slice(&norm);
        self.verts.extend_from_slice(&col);
        self.verts.push(heat);
        self.verts.push(bid);
        idx
    }

    #[allow(clippy::too_many_arguments)]
    pub fn push_quad(&mut self, p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], p3: [f32; 3], norm: [f32; 3], col: [f32; 3], heat: f32, bid: f32) {
        let i0 = self.push_vert(p0, norm, col, heat, bid);
        let i1 = self.push_vert(p1, norm, col, heat, bid);
        let i2 = self.push_vert(p2, norm, col, heat, bid);
        let i3 = self.push_vert(p3, norm, col, heat, bid);
        self.indices.extend_from_slice(&[i0, i1, i2, i0, i2, i3]);
    }
}

#[inline]
fn shade(c: [f32; 3], k: f32) -> [f32; 3] {
    [(c[0] * k).clamp(0.0, 1.0), (c[1] * k).clamp(0.0, 1.0), (c[2] * k).clamp(0.0, 1.0)]
}

#[inline]
fn hash_u(n: usize) -> f32 {
    let mut x = (n as u32).wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28).wrapping_add(4))) ^ x).wrapping_mul(277803737);
    x = (x >> 22) ^ x;
    (x as f32) / (u32::MAX as f32)
}

#[allow(clippy::too_many_arguments)]
fn push_box_bid(m: &mut MeshData, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32, col: [f32; 3], top_col: [f32; 3], heat: f32, bid: f32) {
    m.push_quad([x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0], [0.0, 1.0, 0.0], top_col, heat, bid);
    m.push_quad([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [0.0, 0.0, 1.0], col, heat, bid);
    m.push_quad([x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [0.0, 0.0, -1.0], col, heat, bid);
    m.push_quad([x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [1.0, 0.0, 0.0], shade(col, 0.94), heat, bid);
    m.push_quad([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], [-1.0, 0.0, 0.0], shade(col, 0.90), heat, bid);
}

/// Build terrain heightfield mesh centered on origin ([-1100..1100], 88x88 grid)
/// with asphalt crossroads, coastal shoreline gradient, and palm groves around town edges.
pub fn build_terrain_mesh(map: &MapFull, terrain: &Terrain) -> MeshData {
    let pal = palette_by_key(map.pal);
    let half = 1100.0_f32;
    let grid = 88usize;
    let step = (half * 2.0) / grid as f32;
    let mut m = MeshData::default();
    let stride = grid + 1;

    for iz in 0..=grid {
        for ix in 0..=grid {
            let x = -half + ix as f32 * step;
            let z = -half + iz as f32 * step;
            let y = terrain.ground_h(x, z);
            let h_l = terrain.ground_h(x - step, z);
            let h_r = terrain.ground_h(x + step, z);
            let h_d = terrain.ground_h(x, z - step);
            let h_u = terrain.ground_h(x, z + step);
            let nx = h_l - h_r;
            let ny = 2.0 * step;
            let nz = h_d - h_u;
            let nl = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-4);
            let in_town = x.hypot(z) < map.town_r;
            let is_sea = map.coast_x.is_some() && y < SEA_Y - 0.1;
            let is_shore = map.coast_x.is_some() && !is_sea && y < SEA_Y + 2.2;
            let on_road = !is_sea && in_town && (x.abs() < 11.0 || z.abs() < 11.0);
            let col = if is_sea {
                [0.12, 0.27, 0.36]
            } else if is_shore {
                [0.74, 0.68, 0.54]
            } else if on_road {
                [0.19, 0.19, 0.18]
            } else if in_town {
                pal.town_c
            } else {
                let k = ((y / 40.0) + 0.5).clamp(0.0, 1.0);
                [
                    pal.g0[0] + (pal.g1[0] - pal.g0[0]) * k,
                    pal.g0[1] + (pal.g1[1] - pal.g0[1]) * k,
                    pal.g0[2] + (pal.g1[2] - pal.g0[2]) * k,
                ]
            };
            let heat = if is_sea {
                0.18
            } else if on_road {
                0.50
            } else if in_town {
                0.36
            } else {
                0.28
            };
            m.push_vert([x, if is_sea { SEA_Y } else { y }, z], [nx / nl, ny / nl, nz / nl], col, heat, 0.0);
        }
    }
    for iz in 0..grid {
        for ix in 0..grid {
            let a = (iz * stride + ix) as u32;
            let b = a + 1;
            let c = a + stride as u32;
            let d = c + 1;
            m.indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    // Add lightweight procedural date palms & scrub around town outskirts
    let tree_count = (48.0 * map.palms.max(0.35)) as usize;
    for i in 0..tree_count {
        let a = hash_u(i * 17 + map.seed as usize) * std::f32::consts::TAU;
        let r = map.town_r * (0.45 + hash_u(i * 31 + 7) * 0.72);
        let px = a.cos() * r;
        let pz = a.sin() * r;
        let py = terrain.ground_h(px, pz);
        if map.coast_x.is_some() && py < SEA_Y + 0.8 {
            continue;
        }
        if px.abs() < 18.0 || pz.abs() < 18.0 {
            continue; // keep main crossroads clear
        }
        let h = 6.5 + hash_u(i * 43 + 13) * 4.5;
        push_palm(&mut m, px, py, pz, h, a);
    }

    m
}

fn push_palm(m: &mut MeshData, x: f32, y: f32, z: f32, h: f32, yaw: f32) {
    let trunk_col = [0.34, 0.24, 0.14];
    let frond_col = [0.19, 0.34, 0.15];
    push_rot_box(m, x, y, z, yaw, 0.52, h, 0.52, trunk_col, 0.26);
    for i in 0..6 {
        let fa = yaw + (i as f32) * (std::f32::consts::TAU / 6.0);
        let (c, s) = (fa.cos(), fa.sin());
        let fx = x + c * 1.9;
        let fz = z + s * 1.9;
        push_rot_box(m, fx, y + h - 0.15, fz, fa, 3.8, 0.22, 0.72, frond_col, 0.24);
    }
}

/// Build detailed town buildings mesh carrying each building's `BSTATE` id.
pub fn build_buildings_mesh(sw: &StructureWorld) -> MeshData {
    let mut m = MeshData::default();
    for b in &sw.bld {
        push_building_detailed(&mut m, b);
    }
    m
}

fn push_building_detailed(m: &mut MeshData, b: &BuildingRecord) {
    let (x0, x1, z0, z1, y0, y1) = (b.x0, b.x1, b.z0, b.z1, b.y0, b.orig_y1);
    let col = b.color;
    let roof = shade(col, 0.80);
    let parapet = shade(col, 0.90);
    let win_col = [0.09, 0.10, 0.12];
    let heat = 0.42_f32;
    let bid = b.id as f32;

    if b.kind == BuildingKind::Wall {
        push_box_bid(m, x0, y0, z0, x1, y1, z1, col, shade(col, 0.86), 0.39, bid);
        return;
    }

    let w = (x1 - x0).abs();
    let d = (z1 - z0).abs();
    let h = (y1 - y0).max(2.0);
    let cx = (x0 + x1) * 0.5;
    let cz = (z0 + z1) * 0.5;

    // Main building body
    push_box_bid(m, x0, y0, z0, x1, y1, z1, col, roof, heat, bid);

    // Parapet walls framing the flat roof
    if w > 3.5 && d > 3.5 {
        let pt = 0.48_f32;
        let ph = 0.75_f32;
        push_box_bid(m, x0, y1, z1 - pt, x1, y1 + ph, z1, parapet, parapet, heat, bid);
        push_box_bid(m, x0, y1, z0, x1, y1 + ph, z0 + pt, parapet, parapet, heat, bid);
        push_box_bid(m, x1 - pt, y1, z0 + pt, x1, y1 + ph, z1 - pt, parapet, parapet, heat, bid);
        push_box_bid(m, x0, y1, z0 + pt, x0 + pt, y1 + ph, z1 - pt, parapet, parapet, heat, bid);
    }

    // Recessed dark window bands per floor (north/south/east/west)
    let floors = ((h / 3.3).floor() as usize).clamp(1, 7);
    let out = 0.08_f32;
    for f in 0..floors {
        let wy0 = y0 + 1.15 + f as f32 * 3.3;
        let wy1 = (wy0 + 1.05).min(y1 - 0.5);
        if wy1 <= wy0 {
            continue;
        }
        let hw = (w * 0.28).max(0.8);
        let hd = (d * 0.28).max(0.8);
        // Front/back (+Z / -Z)
        m.push_quad([cx - hw, wy0, z1 + out], [cx + hw, wy0, z1 + out], [cx + hw, wy1, z1 + out], [cx - hw, wy1, z1 + out], [0.0, 0.0, 1.0], win_col, 0.55, bid);
        m.push_quad([cx + hw, wy0, z0 - out], [cx - hw, wy0, z0 - out], [cx - hw, wy1, z0 - out], [cx + hw, wy1, z0 - out], [0.0, 0.0, -1.0], win_col, 0.55, bid);
        // Sides (+X / -X)
        m.push_quad([x1 + out, wy0, cz + hd], [x1 + out, wy0, cz - hd], [x1 + out, wy1, cz - hd], [x1 + out, wy1, cz + hd], [1.0, 0.0, 0.0], win_col, 0.55, bid);
        m.push_quad([x0 - out, wy0, cz - hd], [x0 - out, wy0, cz + hd], [x0 - out, wy1, cz + hd], [x0 - out, wy1, cz - hd], [-1.0, 0.0, 0.0], win_col, 0.55, bid);
    }

    // Seeded rooftop clutter (water tank / AC unit / stairwell penthouse)
    let r0 = hash_u(b.id * 29 + 3);
    if w > 6.5 && d > 6.5 {
        if r0 > 0.35 {
            // Metal water tank
            let tx = cx + w * 0.22;
            let tz = cz + d * 0.18;
            push_box_bid(m, tx - 0.85, y1, tz - 0.85, tx + 0.85, y1 + 1.5, tz + 0.85, [0.34, 0.36, 0.35], [0.40, 0.42, 0.40], 0.32, bid);
        }
        if r0 > 0.58 && floors >= 2 {
            // Stairwell penthouse
            let px = cx - w * 0.18;
            let pz = cz - d * 0.16;
            push_box_bid(m, px - 1.6, y1, pz - 1.6, px + 1.6, y1 + 2.4, pz + 1.6, shade(col, 0.92), roof, 0.40, bid);
        }
        if r0 < 0.48 {
            // Warm AC condenser unit (stands out slightly in FLIR thermal!)
            let ax = cx - w * 0.22;
            let az = cz + d * 0.22;
            push_box_bid(m, ax - 0.7, y1, az - 0.55, ax + 0.7, y1 + 0.85, az + 0.55, [0.46, 0.46, 0.44], [0.38, 0.38, 0.36], 0.68, bid);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn push_entity_box(m: &mut MeshData, cx: f32, cy: f32, cz: f32, sx: f32, sy: f32, sz: f32, col: [f32; 3], heat: f32) {
    let (x0, x1) = (cx - sx * 0.5, cx + sx * 0.5);
    let (y0, y1) = (cy, cy + sy);
    let (z0, z1) = (cz - sz * 0.5, cz + sz * 0.5);
    push_box_bid(m, x0, y0, z0, x1, y1, z1, col, col, heat, 0.0);
}

#[allow(clippy::too_many_arguments)]
fn push_rot_box(m: &mut MeshData, cx: f32, cy: f32, cz: f32, yaw: f32, lx: f32, ly: f32, lz: f32, col: [f32; 3], heat: f32) {
    let (c, s) = (yaw.cos(), yaw.sin());
    let xform = |px: f32, py: f32, pz: f32| -> [f32; 3] {
        [cx + px * c - pz * s, cy + py, cz + px * s + pz * c]
    };
    let (hx, hz) = (lx * 0.5, lz * 0.5);
    let p000 = xform(-hx, 0.0, -hz);
    let p100 = xform(hx, 0.0, -hz);
    let p101 = xform(hx, 0.0, hz);
    let p001 = xform(-hx, 0.0, hz);
    let p010 = xform(-hx, ly, -hz);
    let p110 = xform(hx, ly, -hz);
    let p111 = xform(hx, ly, hz);
    let p011 = xform(-hx, ly, hz);
    m.push_quad(p011, p111, p110, p010, [0.0, 1.0, 0.0], col, heat, 0.0);
    m.push_quad(p001, p101, p111, p011, [-s, 0.0, c], col, heat, 0.0);
    m.push_quad(p100, p000, p010, p110, [s, 0.0, -c], col, heat, 0.0);
    m.push_quad(p101, p100, p110, p111, [c, 0.0, s], shade(col, 0.94), heat, 0.0);
    m.push_quad(p000, p001, p011, p010, [-c, 0.0, -s], shade(col, 0.90), heat, 0.0);
}

/// Multi-part human silhouette (legs + torso + head/helmet + rifle for combatants).
pub fn push_human_mesh(m: &mut MeshData, h: &Human) {
    let (col, heat) = match h.team {
        Team::Friendly => ([0.42, 0.85, 0.96], 1.08),
        Team::Enemy => {
            if h.is_zombie() {
                ([0.78, 0.72, 0.65], h.heat)
            } else {
                ([0.88, 0.42, 0.32], 0.98)
            }
        }
        Team::Civilian => ([0.84, 0.82, 0.72], 0.72),
    };
    let s = h.scale;
    let (c, sn) = (h.yaw.cos(), h.yaw.sin());
    // Legs
    push_rot_box(m, h.x - sn * 0.14 * s, h.y, h.z + c * 0.14 * s, h.yaw, 0.22 * s, 0.76 * s, 0.22 * s, shade(col, 0.78), heat - 0.04);
    push_rot_box(m, h.x + sn * 0.14 * s, h.y, h.z - c * 0.14 * s, h.yaw, 0.22 * s, 0.76 * s, 0.22 * s, shade(col, 0.78), heat - 0.04);
    // Torso
    push_rot_box(m, h.x, h.y + 0.74 * s, h.z, h.yaw, 0.40 * s, 0.68 * s, 0.60 * s, col, heat);
    // Head / helmet
    push_entity_box(m, h.x, h.y + 1.42 * s, h.z, 0.34 * s, 0.36 * s, 0.34 * s, shade(col, 1.06), heat + 0.08);
    // Weapon barrel on armed combatants
    if matches!(h.team, Team::Friendly | Team::Enemy) && !h.is_zombie() {
        push_rot_box(m, h.x + c * 0.48 * s, h.y + 1.08 * s, h.z + sn * 0.48 * s, h.yaw, 0.72 * s, 0.10 * s, 0.10 * s, [0.16, 0.16, 0.16], heat + 0.14);
    }
}

/// Detailed multi-part vehicle silhouettes tuned for both daylight & FLIR thermal readability.
pub fn push_vehicle_mesh(m: &mut MeshData, v: &Vehicle) {
    let len = v.kind.half_len() * 1.95;
    let wid = match v.kind {
        VehicleKind::Tank | VehicleKind::Bmp | VehicleKind::Apc | VehicleKind::Zsu => 3.5,
        VehicleKind::LandingCraft => 4.4,
        _ => 2.5,
    };
    let (c, s) = (v.yaw.cos(), v.yaw.sin());
    let base_col = if v.burning {
        [1.0, 0.48, 0.16]
    } else {
        match v.kind {
            VehicleKind::Tank => [0.34, 0.36, 0.29],
            VehicleKind::Tanker => [0.70, 0.64, 0.56],
            VehicleKind::Technical => [0.42, 0.40, 0.36],
            _ => [0.36, 0.38, 0.33],
        }
    };
    let heat = if v.burning { 1.40 } else { 0.88 };
    let dark = [0.14, 0.15, 0.15];

    match v.kind {
        VehicleKind::Tank => {
            // Left & right tracks
            push_rot_box(m, v.x - s * 1.42, v.y, v.z + c * 1.42, v.yaw, len * 0.96, 0.95, 0.72, dark, heat + 0.08);
            push_rot_box(m, v.x + s * 1.42, v.y, v.z - c * 1.42, v.yaw, len * 0.96, 0.95, 0.72, dark, heat + 0.08);
            // Armored hull + hot rear engine deck
            push_rot_box(m, v.x, v.y + 0.55, v.z, v.yaw, len, 1.05, wid * 0.88, base_col, heat);
            push_rot_box(m, v.x - c * len * 0.32, v.y + 1.55, v.z - s * len * 0.32, v.yaw, len * 0.26, 0.18, wid * 0.72, dark, heat + 0.22);
            // Turret + hatch + long main cannon
            push_rot_box(m, v.x + c * len * 0.05, v.y + 1.58, v.z + s * len * 0.05, v.yaw, len * 0.42, 0.98, wid * 0.68, shade(base_col, 1.08), heat + 0.06);
            push_rot_box(m, v.x + c * len * 0.50, v.y + 1.98, v.z + s * len * 0.50, v.yaw, len * 0.62, 0.24, 0.24, dark, heat + 0.18);
        }
        VehicleKind::Bmp | VehicleKind::Apc => {
            push_rot_box(m, v.x, v.y + 0.40, v.z, v.yaw, len, 1.25, wid, base_col, heat);
            // Wheel/track skirt shadow
            push_rot_box(m, v.x - s * (wid * 0.48), v.y, v.z + c * (wid * 0.48), v.yaw, len * 0.90, 0.65, 0.42, dark, heat + 0.05);
            push_rot_box(m, v.x + s * (wid * 0.48), v.y, v.z - c * (wid * 0.48), v.yaw, len * 0.90, 0.65, 0.42, dark, heat + 0.05);
            // Offset turret + autocannon
            push_rot_box(m, v.x + c * len * 0.06, v.y + 1.65, v.z + s * len * 0.06, v.yaw, len * 0.28, 0.72, wid * 0.50, shade(base_col, 1.10), heat + 0.06);
            push_rot_box(m, v.x + c * len * 0.34, v.y + 1.92, v.z + s * len * 0.34, v.yaw, len * 0.38, 0.16, 0.16, dark, heat + 0.16);
        }
        VehicleKind::Zsu => {
            push_rot_box(m, v.x, v.y + 0.38, v.z, v.yaw, len, 1.35, wid, base_col, heat);
            push_rot_box(m, v.x, v.y + 1.72, v.z, v.yaw, len * 0.44, 0.92, wid * 0.68, shade(base_col, 1.06), heat + 0.06);
            // Twin AA barrels
            push_rot_box(m, v.x + c * len * 0.35 - s * 0.35, v.y + 2.25, v.z + s * len * 0.35 + c * 0.35, v.yaw, len * 0.44, 0.18, 0.16, dark, heat + 0.20);
            push_rot_box(m, v.x + c * len * 0.35 + s * 0.35, v.y + 2.25, v.z + s * len * 0.35 - c * 0.35, v.yaw, len * 0.44, 0.18, 0.16, dark, heat + 0.20);
        }
        VehicleKind::Tanker => {
            // Cab + windshield
            push_rot_box(m, v.x + c * len * 0.32, v.y + 0.55, v.z + s * len * 0.32, v.yaw, len * 0.28, 1.65, wid * 0.92, shade(base_col, 0.85), heat + 0.12);
            push_rot_box(m, v.x + c * len * 0.46, v.y + 1.40, v.z + s * len * 0.46, v.yaw, 0.12, 0.58, wid * 0.78, dark, 0.42);
            // Chassis + large fuel drum
            push_rot_box(m, v.x, v.y + 0.35, v.z, v.yaw, len, 0.48, wid * 0.88, dark, heat);
            push_rot_box(m, v.x - c * len * 0.14, v.y + 0.85, v.z - s * len * 0.14, v.yaw, len * 0.62, 1.65, wid * 0.96, base_col, heat + 0.08);
        }
        VehicleKind::Technical => {
            // Chassis + 4 wheels
            push_rot_box(m, v.x, v.y + 0.42, v.z, v.yaw, len, 0.82, wid, base_col, heat);
            for lx in [-len * 0.32, len * 0.32] {
                for lz in [-wid * 0.50, wid * 0.50] {
                    push_rot_box(m, v.x + c * lx - s * lz, v.y, v.z + s * lx + c * lz, v.yaw, 0.78, 0.72, 0.36, dark, heat + 0.08);
                }
            }
            // Cab + dark windshield + bed gun mount
            push_rot_box(m, v.x + c * len * 0.15, v.y + 1.24, v.z + s * len * 0.15, v.yaw, len * 0.34, 0.88, wid * 0.88, shade(base_col, 1.06), heat + 0.05);
            push_rot_box(m, v.x + c * len * 0.32, v.y + 1.38, v.z + s * len * 0.32, v.yaw, 0.10, 0.48, wid * 0.76, dark, 0.40);
            push_rot_box(m, v.x - c * len * 0.25, v.y + 1.24, v.z - s * len * 0.25, v.yaw, 0.25, 0.85, 0.25, dark, heat + 0.10);
            push_rot_box(m, v.x - c * len * 0.10, v.y + 1.98, v.z - s * len * 0.10, v.yaw, 1.85, 0.14, 0.14, dark, heat + 0.18);
        }
        VehicleKind::LandingCraft => {
            push_rot_box(m, v.x, v.y, v.z, v.yaw, len, 0.65, wid, base_col, heat);
            push_rot_box(m, v.x - s * (wid * 0.46), v.y + 0.65, v.z + c * (wid * 0.46), v.yaw, len * 0.96, 1.15, 0.28, shade(base_col, 1.08), heat);
            push_rot_box(m, v.x + s * (wid * 0.46), v.y + 0.65, v.z - c * (wid * 0.46), v.yaw, len * 0.96, 1.15, 0.28, shade(base_col, 1.08), heat);
            push_rot_box(m, v.x - c * len * 0.34, v.y + 0.65, v.z - s * len * 0.34, v.yaw, len * 0.26, 2.1, wid * 0.62, shade(base_col, 0.92), heat + 0.10);
        }
        _ => {
            // Truck & utility vehicles
            push_rot_box(m, v.x, v.y + 0.42, v.z, v.yaw, len, 1.15, wid, base_col, heat);
            push_rot_box(m, v.x + c * len * 0.30, v.y + 1.55, v.z + s * len * 0.30, v.yaw, len * 0.28, 1.02, wid * 0.90, shade(base_col, 1.08), heat + 0.08);
            push_rot_box(m, v.x + c * len * 0.44, v.y + 1.72, v.z + s * len * 0.44, v.yaw, 0.10, 0.52, wid * 0.78, dark, 0.40);
        }
    }
}

/// Multi-part Mi-24 Hind gunship silhouette with tandem canopy, rocket pods, tail rotor, and spinning main rotor.
pub fn push_helo_mesh(m: &mut MeshData, hl: &EnemyHelo, time: f32) {
    let col = [0.28, 0.32, 0.28];
    let dark = [0.14, 0.16, 0.16];
    let (c, s) = (hl.yaw.cos(), hl.yaw.sin());
    // Main fuselage + tandem canopy
    push_rot_box(m, hl.x, hl.y, hl.z, hl.yaw, 9.6, 2.4, 2.5, col, 1.12);
    push_rot_box(m, hl.x + c * 4.2, hl.y + 0.4, hl.z + s * 4.2, hl.yaw, 3.2, 1.6, 1.6, dark, 0.98);
    // Hot twin engine nacelles
    push_rot_box(m, hl.x + c * 0.8, hl.y + 2.1, hl.z + s * 0.8, hl.yaw, 3.6, 0.75, 2.2, dark, 1.38);
    // Tail boom + vertical fin + spinning tail rotor
    push_rot_box(m, hl.x - c * 7.0, hl.y + 0.85, hl.z - s * 7.0, hl.yaw, 6.4, 0.85, 0.68, col, 0.96);
    push_rot_box(m, hl.x - c * 10.0, hl.y + 1.2, hl.z - s * 10.0, hl.yaw, 1.3, 2.4, 0.32, col, 0.90);
    // Stub wings + rocket pods
    push_rot_box(m, hl.x + c * 0.2, hl.y + 1.0, hl.z + s * 0.2, hl.yaw, 1.9, 0.36, 7.2, col, 0.92);
    push_rot_box(m, hl.x + c * 0.2 - s * 3.1, hl.y + 0.55, hl.z + s * 0.2 + c * 3.1, hl.yaw, 1.4, 0.55, 0.55, dark, 0.96);
    push_rot_box(m, hl.x + c * 0.2 + s * 3.1, hl.y + 0.55, hl.z + s * 0.2 - c * 3.1, hl.yaw, 1.4, 0.55, 0.55, dark, 0.96);
    // Spinning 5-blade main rotor
    let ra = time * 26.0;
    for i in 0..5 {
        let a = ra + (i as f32) * (std::f32::consts::TAU / 5.0);
        push_rot_box(m, hl.x + a.cos() * 3.4, hl.y + 2.95, hl.z + a.sin() * 3.4, a, 6.8, 0.10, 0.36, dark, 0.82);
    }
}

/// Smooth-normal low-poly faceted puff sphere (replaces boxy cubes for smoke/fire clouds).
pub fn push_particle_mesh(m: &mut MeshData, p: &Particle) {
    let r = (p.size * 0.55).max(0.28);
    let (cx, cy, cz) = (p.x, p.y, p.z);
    let v_top = [cx, cy + r, cz];
    let v_bot = [cx, cy - r, cz];
    let ring = [
        [cx + r, cy, cz],
        [cx, cy, cz + r],
        [cx - r, cy, cz],
        [cx, cy, cz - r],
    ];
    let push_tri = |m: &mut MeshData, a: [f32; 3], b: [f32; 3], c: [f32; 3], col: [f32; 3], heat: f32| {
        let norm_of = |pt: [f32; 3]| -> [f32; 3] {
            let nx = pt[0] - cx;
            let ny = pt[1] - cy;
            let nz = pt[2] - cz;
            let l = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-4);
            [nx / l, ny / l, nz / l]
        };
        let i0 = m.push_vert(a, norm_of(a), col, heat, 0.0);
        let i1 = m.push_vert(b, norm_of(b), col, heat, 0.0);
        let i2 = m.push_vert(c, norm_of(c), col, heat, 0.0);
        m.indices.extend_from_slice(&[i0, i1, i2]);
    };
    let top_col = shade(p.color, 1.08);
    let bot_col = shade(p.color, 0.78);
    for i in 0..4 {
        let j = (i + 1) % 4;
        push_tri(m, ring[i], v_top, ring[j], top_col, p.heat);
        push_tri(m, ring[j], v_bot, ring[i], bot_col, p.heat * 0.92);
    }
}

/// True 3D oriented tracer beam aligned directly along `(dx, dy, dz)` from muzzle to target.
pub fn push_tracer_mesh(m: &mut MeshData, t: &TracerStreak) {
    let head = t.traveled.min(t.dist);
    let tail = (t.traveled - t.len).max(0.0);
    if head <= tail {
        return;
    }
    let dl = (t.dx * t.dx + t.dy * t.dy + t.dz * t.dz).sqrt().max(1e-4);
    let fwd = [t.dx / dl, t.dy / dl, t.dz / dl];
    let up_ref = if fwd[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    // right = normalize(cross(fwd, up_ref))
    let rx = fwd[1] * up_ref[2] - fwd[2] * up_ref[1];
    let ry = fwd[2] * up_ref[0] - fwd[0] * up_ref[2];
    let rz = fwd[0] * up_ref[1] - fwd[1] * up_ref[0];
    let rl = (rx * rx + ry * ry + rz * rz).sqrt().max(1e-4);
    let r = [rx / rl, ry / rl, rz / rl];
    // up = cross(right, fwd)
    let u = [
        r[1] * fwd[2] - r[2] * fwd[1],
        r[2] * fwd[0] - r[0] * fwd[2],
        r[0] * fwd[1] - r[1] * fwd[0],
    ];
    let hw = 0.20_f32;
    let p_a = [t.x0 + fwd[0] * tail, t.y0 + fwd[1] * tail, t.z0 + fwd[2] * tail];
    let p_b = [t.x0 + fwd[0] * head, t.y0 + fwd[1] * head, t.z0 + fwd[2] * head];
    let add = |p: [f32; 3], v: [f32; 3], k: f32| [p[0] + v[0] * k, p[1] + v[1] * k, p[2] + v[2] * k];
    // Crossed billboard ribbons (two perpendicular planes along the true 3D flight ray)
    m.push_quad(add(p_a, r, -hw), add(p_b, r, -hw), add(p_b, r, hw), add(p_a, r, hw), u, t.color, 1.65, 0.0);
    m.push_quad(add(p_a, u, -hw), add(p_b, u, -hw), add(p_b, u, hw), add(p_a, u, hw), r, t.color, 1.65, 0.0);
}

pub fn push_shock_ring(m: &mut MeshData, r: &ShockRing) {
    let segs = 20usize;
    let alpha = 1.0 - (r.age / r.life).clamp(0.0, 1.0);
    let heat = 0.5 + 0.75 * alpha;
    let col = [0.95, 0.85, 0.65];
    for i in 0..segs {
        let a0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let a1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU;
        let cx = r.x + ((a0 + a1) * 0.5).cos() * r.radius;
        let cz = r.z + ((a0 + a1) * 0.5).sin() * r.radius;
        let seg_len = 2.0 * r.radius * (std::f32::consts::PI / segs as f32) * 1.05;
        push_rot_box(m, cx, r.y, cz, (a0 + a1) * 0.5 + std::f32::consts::FRAC_PI_2, seg_len, 0.48 * alpha + 0.14, 1.3, col, heat);
    }
}
