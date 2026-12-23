//! Mesh vertex builder matching `crates/app/src/shaders/lit.vert` attributes verbatim:
//! loc 0: vec3  a_pos
//! loc 1: vec3  a_nrm
//! loc 2: vec3  a_col
//! loc 3: float a_heat
//! loc 4: float a_bid

use spectre_sim::constants::SEA_Y;
use spectre_sim::entities::{EnemyHelo, Human, Team, Vehicle, VehicleKind};
use spectre_sim::fx::{Particle, ShockRing, TracerStreak};
use spectre_sim::maps::{palette_by_key, MapFull};
use spectre_sim::structures::{BuildingRecord, StructureWorld};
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

/// Build terrain heightfield mesh centered on origin ([-1100..1100], 88x88 grid).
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
            let col = if is_sea {
                [0.14, 0.28, 0.36]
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
            let heat = if is_sea { 0.20 } else if in_town { 0.36 } else { 0.28 };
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
    m
}

/// Build town buildings mesh from `StructureWorld` carrying each building's `BSTATE` id.
pub fn build_buildings_mesh(sw: &StructureWorld) -> MeshData {
    let mut m = MeshData::default();
    for b in &sw.bld {
        push_building_box(&mut m, b);
    }
    m
}

fn push_building_box(m: &mut MeshData, b: &BuildingRecord) {
    let (x0, x1, z0, z1, y0, y1) = (b.x0, b.x1, b.z0, b.z1, b.y0, b.orig_y1);
    let col = b.color;
    let roof = [col[0] * 0.86, col[1] * 0.86, col[2] * 0.86];
    let heat = 0.42_f32;
    let bid = b.id as f32;

    m.push_quad([x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0], [0.0, 1.0, 0.0], roof, heat, bid);
    m.push_quad([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [0.0, 0.0, 1.0], col, heat, bid);
    m.push_quad([x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [0.0, 0.0, -1.0], col, heat, bid);
    m.push_quad([x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [1.0, 0.0, 0.0], col, heat, bid);
    m.push_quad([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], [-1.0, 0.0, 0.0], col, heat, bid);
}

#[allow(clippy::too_many_arguments)]
pub fn push_entity_box(m: &mut MeshData, cx: f32, cy: f32, cz: f32, sx: f32, sy: f32, sz: f32, col: [f32; 3], heat: f32) {
    let (x0, x1) = (cx - sx * 0.5, cx + sx * 0.5);
    let (y0, y1) = (cy, cy + sy);
    let (z0, z1) = (cz - sz * 0.5, cz + sz * 0.5);
    m.push_quad([x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0], [0.0, 1.0, 0.0], col, heat, 0.0);
    m.push_quad([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [0.0, 0.0, 1.0], col, heat, 0.0);
    m.push_quad([x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [0.0, 0.0, -1.0], col, heat, 0.0);
    m.push_quad([x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [1.0, 0.0, 0.0], col, heat, 0.0);
    m.push_quad([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], [-1.0, 0.0, 0.0], col, heat, 0.0);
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
    m.push_quad(p101, p100, p110, p111, [c, 0.0, s], col, heat, 0.0);
    m.push_quad(p000, p001, p011, p010, [-c, 0.0, -s], col, heat, 0.0);
}

/// Multi-part human silhouette (torso + head).
pub fn push_human_mesh(m: &mut MeshData, h: &Human) {
    let (col, heat) = match h.team {
        Team::Friendly => ([0.48, 0.88, 0.96], 1.05),
        Team::Enemy => {
            if h.is_zombie() { ([0.78, 0.72, 0.65], h.heat) } else { ([0.95, 0.45, 0.35], 0.96) }
        }
        Team::Civilian => ([0.85, 0.85, 0.75], 0.72),
    };
    let s = h.scale;
    push_rot_box(m, h.x, h.y, h.z, h.yaw, 0.58 * s, 1.35 * s, 0.38 * s, col, heat);
    push_entity_box(m, h.x, h.y + 1.35 * s, h.z, 0.36 * s, 0.38 * s, 0.36 * s, col, heat + 0.06);
}

/// Multi-part vehicle silhouette (hull + cab/turret + barrel on armor).
pub fn push_vehicle_mesh(m: &mut MeshData, v: &Vehicle) {
    let len = v.kind.half_len() * 1.9;
    let wid = match v.kind {
        VehicleKind::Tank | VehicleKind::Bmp | VehicleKind::Apc | VehicleKind::Zsu => 3.4,
        VehicleKind::LandingCraft => 4.2,
        _ => 2.5,
    };
    let col = if v.burning { [1.0, 0.48, 0.16] } else { [0.38, 0.38, 0.34] };
    let heat = if v.burning { 1.35 } else { 0.88 };
    push_rot_box(m, v.x, v.y, v.z, v.yaw, len, 1.5, wid, col, heat);
    match v.kind {
        VehicleKind::Tank | VehicleKind::Bmp | VehicleKind::Zsu => {
            push_rot_box(m, v.x, v.y + 1.5, v.z, v.yaw, len * 0.42, 0.95, wid * 0.68, col, heat + 0.05);
            let (c, s) = (v.yaw.cos(), v.yaw.sin());
            push_rot_box(m, v.x + c * len * 0.42, v.y + 1.9, v.z + s * len * 0.42, v.yaw, len * 0.46, 0.25, 0.25, col, heat + 0.12);
        }
        VehicleKind::Truck | VehicleKind::Tanker | VehicleKind::Technical => {
            let (c, s) = (v.yaw.cos(), v.yaw.sin());
            push_rot_box(m, v.x + c * len * 0.28, v.y + 1.5, v.z + s * len * 0.28, v.yaw, len * 0.28, 1.1, wid * 0.88, col, heat + 0.04);
        }
        _ => {}
    }
}

/// Multi-part enemy Hind gunship silhouette with spinning main rotor.
pub fn push_helo_mesh(m: &mut MeshData, hl: &EnemyHelo, time: f32) {
    let col = [0.28, 0.32, 0.28];
    push_rot_box(m, hl.x, hl.y, hl.z, hl.yaw, 9.2, 2.5, 2.6, col, 1.12);
    let (c, s) = (hl.yaw.cos(), hl.yaw.sin());
    // Tail boom
    push_rot_box(m, hl.x - c * 6.8, hl.y + 0.8, hl.z - s * 6.8, hl.yaw, 6.2, 0.9, 0.7, col, 0.95);
    // Stub wings
    push_rot_box(m, hl.x, hl.y + 1.1, hl.z, hl.yaw, 1.8, 0.35, 6.6, col, 0.92);
    // Spinning main rotor blades
    let ra = time * 26.0;
    push_rot_box(m, hl.x, hl.y + 2.8, hl.z, ra, 13.0, 0.12, 0.45, [0.22, 0.22, 0.22], 0.80);
    push_rot_box(m, hl.x, hl.y + 2.8, hl.z, ra + std::f32::consts::FRAC_PI_2, 13.0, 0.12, 0.45, [0.22, 0.22, 0.22], 0.80);
}

pub fn push_particle_mesh(m: &mut MeshData, p: &Particle) {
    let s = p.size.max(0.4);
    push_entity_box(m, p.x, p.y - s * 0.5, p.z, s, s, s, p.color, p.heat);
}

pub fn push_tracer_mesh(m: &mut MeshData, t: &TracerStreak) {
    let head = t.traveled.min(t.dist);
    let tail = (t.traveled - t.len).max(0.0);
    if head <= tail {
        return;
    }
    let mid = (head + tail) * 0.5;
    let cx = t.x0 + t.dx * mid;
    let cy = t.y0 + t.dy * mid;
    let cz = t.z0 + t.dz * mid;
    let yaw = t.dz.atan2(t.dx);
    push_rot_box(m, cx, cy, cz, yaw, head - tail, 0.38, 0.38, t.color, 1.5);
}

pub fn push_shock_ring(m: &mut MeshData, r: &ShockRing) {
    let segs = 12usize;
    let alpha = 1.0 - (r.age / r.life).clamp(0.0, 1.0);
    let heat = 0.5 + 0.7 * alpha;
    let col = [0.95, 0.85, 0.65];
    for i in 0..segs {
        let a0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let a1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU;
        let cx = r.x + ((a0 + a1) * 0.5).cos() * r.radius;
        let cz = r.z + ((a0 + a1) * 0.5).sin() * r.radius;
        let seg_len = 2.0 * r.radius * (std::f32::consts::PI / segs as f32);
        push_rot_box(m, cx, r.y, cz, (a0 + a1) * 0.5 + std::f32::consts::FRAC_PI_2, seg_len, 0.45 * alpha + 0.15, 1.2, col, heat);
    }
}
