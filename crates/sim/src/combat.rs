//! Pure Rust projectile, guided missile/bomb, SAM, and shockwave blast simulation
//! ported from `assets/index.html:15303-15400`, `19462-19556`, and `20034-20190`.

use crate::constants::{WeaponKind, WeaponSpec};
use crate::entities::{EnemyHelo, Human, Team, Vehicle};
use crate::structures::{CollapseEvent, StructureWorld};
use crate::terrain::Terrain;

#[derive(Debug, Clone)]
pub struct GuidedRound {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub speed: f32,
    pub t: f32,
    pub tof: f32,
    pub accel: f32,
    pub max_speed: f32,
    pub kind: WeaponKind,
    pub target: [f32; 3],
    pub fixed_gps: bool,
    pub locked: bool,
    pub blast_r: f32,
    pub dmg: f32,
    pub vdmg: [f32; 3],
    pub bdmg: f32,
    pub shake: f32,
    pub flash: f32,
    pub aa_helo_id: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct ArcRound {
    pub sx: f32,
    pub sy: f32,
    pub sz: f32,
    pub tx: f32,
    pub ty: f32,
    pub tz: f32,
    pub apex: f32,
    pub t: f32,
    pub t_total: f32,
    pub blast_r: f32,
    pub dmg: f32,
    pub vdmg: [f32; 3],
    pub bdmg: f32,
    pub shake: f32,
    pub flash: f32,
}

impl ArcRound {
    /// Player-fired shell/rocket (`tryFire`: `shot.T = dist / W.speed`).
    pub fn from_weapon(spec: &WeaponSpec, from: [f32; 3], target: [f32; 3], apex: f32) -> Self {
        let dx = target[0] - from[0];
        let dy = target[1] - from[1];
        let dz = target[2] - from[2];
        let dist = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0);
        Self {
            sx: from[0], sy: from[1], sz: from[2],
            tx: target[0], ty: target[1], tz: target[2],
            apex,
            t: 0.0,
            t_total: (dist / spec.speed.max(1.0)).max(0.02),
            blast_r: spec.blast_r,
            dmg: spec.dmg,
            vdmg: spec.vdmg,
            bdmg: spec.bdmg,
            shake: spec.shake,
            flash: spec.flash,
        }
    }

    /// `launchArc({sx,sy,sz,tx,ty,tz,apex,speed})`: `T = max(.25, (d + apex*1.2)/speed)`.
    pub fn from_arc(from: [f32; 3], target: [f32; 3], apex: f32, speed: f32, blast_r: f32, dmg: f32, vdmg: [f32; 3], bdmg: f32, shake: f32, flash: f32) -> Self {
        let dx = target[0] - from[0];
        let dy = target[1] - from[1];
        let dz = target[2] - from[2];
        let d = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0);
        Self {
            sx: from[0], sy: from[1], sz: from[2],
            tx: target[0], ty: target[1], tz: target[2],
            apex,
            t: 0.0,
            t_total: ((d + apex * 1.2) / speed.max(1.0)).max(0.25),
            blast_r, dmg, vdmg, bdmg, shake, flash,
        }
    }

    pub fn pos(&self) -> [f32; 3] {
        let k = (self.t / self.t_total).clamp(0.0, 1.0);
        [
            self.sx + (self.tx - self.sx) * k,
            self.sy + (self.ty - self.sy) * k + 4.0 * self.apex * k * (1.0 - k),
            self.sz + (self.tz - self.sz) * k,
        ]
    }
}

#[derive(Debug, Clone)]
pub struct EnemySam {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub t: f32,
    pub dur: f32,
    pub decoy: Option<[f32; 3]>,
}

#[derive(Debug, Clone)]
pub struct BlastWave {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub radius: f32,
    pub dmg: f32,
    pub vdmg: [f32; 3],
    pub bdmg: f32,
    pub t: f32,
    pub speed: f32,
    pub applied_r: f32,
    pub is_nuke: bool,
}

#[derive(Debug, Clone)]
pub struct DetonationEvent {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub radius: f32,
    pub shake: f32,
    pub flash: f32,
    pub kills: u32,
    pub v_kills: u32,
    pub score_gain: u32,
}

impl GuidedRound {
    pub fn from_spec(spec: &WeaponSpec, origin: [f32; 3], target: [f32; 3], aa_helo_id: Option<u32>) -> Self {
        let dx = target[0] - origin[0];
        let dy = target[1] - origin[1];
        let dz = target[2] - origin[2];
        let d = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0);
        Self {
            x: origin[0],
            y: origin[1],
            z: origin[2],
            vx: dx / d,
            vy: dy / d,
            vz: dz / d,
            speed: if spec.kind == WeaponKind::Bomb { 170.0 } else { spec.speed * 0.5 },
            t: 0.0,
            tof: spec.tof.max(1.0),
            accel: spec.accel,
            max_speed: spec.speed,
            kind: spec.kind,
            target,
            fixed_gps: spec.fixed_gps,
            locked: false,
            blast_r: spec.blast_r,
            dmg: spec.dmg,
            vdmg: spec.vdmg,
            bdmg: spec.bdmg,
            shake: spec.shake,
            flash: spec.flash,
            aa_helo_id,
        }
    }
}

/// Apply an instantaneous detonation at (x, y, z), returning kills and score gained.
#[allow(clippy::too_many_arguments)]
pub fn apply_detonation(
    x: f32,
    y: f32,
    z: f32,
    blast_r: f32,
    dmg: f32,
    vdmg: [f32; 3],
    bdmg: f32,
    shake: f32,
    flash: f32,
    terrain: &mut Terrain,
    structures: &mut StructureWorld,
    humans: &mut [Human],
    vehicles: &mut [Vehicle],
    helos: &mut [EnemyHelo],
    collapses: &mut Vec<CollapseEvent>,
) -> DetonationEvent {
    let mut kills = 0u32;
    let mut v_kills = 0u32;
    let mut score_gain = 0u32;

    if blast_r >= 8.0 {
        let crater_depth = (blast_r * 0.08).clamp(0.4, 3.2);
        let crater_seed = (x * 0.37 + z * 0.61).abs().fract();
        terrain.add_crater(x, z, blast_r * 0.35, Some(crater_depth), 0.0, crater_seed);
    }

    for h in humans.iter_mut() {
        if !h.alive {
            continue;
        }
        let d = ((h.x - x).powi(2) + (h.y + 1.0 - y).powi(2) + (h.z - z).powi(2)).sqrt();
        if d < blast_r {
            let k = 1.0 - d / blast_r;
            if h.damage(dmg * k.sqrt()) && h.team == Team::Enemy {
                kills += 1;
                score_gain += if h.is_zombie() { 75 } else { 100 };
            }
        } else if h.team == Team::Enemy && d < blast_r * 1.5 && !h.is_zombie() {
            h.suppress = 4.0;
        }
    }

    for v in vehicles.iter_mut() {
        if !v.alive {
            continue;
        }
        let d = ((v.x - x).hypot(v.z - z) - v.kind.half_len() * 0.6).max(0.0);
        if d < blast_r {
            let k = 1.0 - d / blast_r;
            let tier = v.kind.armor_tier();
            if v.damage(vdmg[tier] * k) && v.team == Team::Enemy {
                v_kills += 1;
                score_gain += v.kind.score_value();
            }
        }
    }

    for hl in helos.iter_mut() {
        if !hl.alive {
            continue;
        }
        let d = ((hl.x - x).powi(2) + (hl.y + 2.0 - y).powi(2) + (hl.z - z).powi(2)).sqrt();
        if d < blast_r + 9.0 {
            let k = (1.0 - d / (blast_r + 9.0)).max(0.2);
            if hl.damage(vdmg[0] * k) {
                v_kills += 1;
                score_gain += 800;
            }
        }
    }

    structures.damage_radius(x, y, z, blast_r * 0.95, bdmg, collapses);

    DetonationEvent { x, y, z, radius: blast_r, shake, flash, kills, v_kills, score_gain }
}

/// Step guided missiles and GPS/laser bombs (matches `updateGuided`, index.html:19462).
#[allow(clippy::too_many_arguments)]
pub fn step_guided(
    guided: &mut Vec<GuidedRound>,
    dt: f32,
    laser: Option<[f32; 3]>,
    terrain: &mut Terrain,
    structures: &mut StructureWorld,
    humans: &mut [Human],
    vehicles: &mut [Vehicle],
    helos: &mut [EnemyHelo],
    collapses: &mut Vec<CollapseEvent>,
) -> Vec<DetonationEvent> {
    let mut dets = Vec::new();
    let mut i = guided.len();
    while i > 0 {
        i -= 1;
        let detonate_at = {
            let m = &mut guided[i];
            m.t += dt;
            if let Some(hid) = m.aa_helo_id {
                if let Some(h) = helos.iter().find(|h| h.id == hid && h.alive) {
                    m.target = [h.x + h.vx * 0.25, h.y + 2.0, h.z + h.vz * 0.25];
                }
            } else if !m.locked && !m.fixed_gps {
                if let Some(l) = laser {
                    let jx = l[0] - m.target[0];
                    let jy = l[1] - m.target[1];
                    let jz = l[2] - m.target[2];
                    let jl = (jx * jx + jy * jy + jz * jz).sqrt();
                    let max_move = (if m.kind == WeaponKind::Bomb { 45.0 } else { 140.0 }) * dt;
                    if jl > max_move && jl > 1e-4 {
                        let k = max_move / jl;
                        m.target = [m.target[0] + jx * k, m.target[1] + jy * k, m.target[2] + jz * k];
                    } else {
                        m.target = l;
                    }
                }
            }
            let dx = m.target[0] - m.x;
            let dy = m.target[1] - m.y;
            let dz = m.target[2] - m.z;
            let d = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0);
            if m.kind == WeaponKind::Missile {
                m.speed = (m.speed + m.accel * dt).min(m.max_speed);
                if d < m.speed * 0.35 {
                    m.locked = true;
                }
                let turn = if m.locked { 1.0 } else { (dt * if m.t < 0.6 { 0.8 } else { 4.5 }).min(1.0) };
                m.vx += (dx / d - m.vx) * turn;
                m.vy += (dy / d - m.vy) * turn;
                m.vz += (dz / d - m.vz) * turn;
            } else {
                let left = m.tof - m.t;
                if left < 1.5 {
                    m.locked = true;
                }
                let want = (d / left.max(0.5)).clamp(170.0, 520.0);
                m.speed += (want - m.speed) * (dt * 3.0).min(1.0);
                let turn = if m.locked { 1.0 } else { (dt * 2.5).min(1.0) };
                m.vx += (dx / d - m.vx) * turn;
                m.vy += (dy / d - m.vy) * turn;
                m.vz += (dz / d - m.vz) * turn;
            }
            let vl = (m.vx * m.vx + m.vy * m.vy + m.vz * m.vz).sqrt().max(1e-4);
            m.vx /= vl;
            m.vy /= vl;
            m.vz /= vl;
            let step = m.speed * dt;
            m.x += m.vx * step;
            m.y += m.vy * step;
            m.z += m.vz * step;

            let hit_gnd = m.y <= terrain.surf_h(m.x, m.z) + 0.3
                || (m.t > 0.3 && structures.point_in_box(m.x, m.y, m.z).is_some());
            if d <= step * 1.1 || d < 2.0 || hit_gnd || m.t > 40.0 {
                Some([m.x, m.y.max(terrain.surf_h(m.x, m.z)), m.z])
            } else {
                None
            }
        };

        if let Some(pos) = detonate_at {
            let m = guided.swap_remove(i);
            dets.push(apply_detonation(
                pos[0], pos[1], pos[2],
                m.blast_r, m.dmg, m.vdmg, m.bdmg, m.shake, m.flash,
                terrain, structures, humans, vehicles, helos, collapses,
            ));
        }
    }
    dets
}

/// Step unguided rockets/shells (`shells` + arc rounds, `index.html:15266-15320`,
/// `19590-19605`). Player shells travel ballistically to the reticle target; the
/// explosion is applied on arrival, matching `detonate` timing.
#[allow(clippy::too_many_arguments)]
pub fn step_arcs(
    arcs: &mut Vec<ArcRound>,
    dt: f32,
    terrain: &mut Terrain,
    structures: &mut StructureWorld,
    humans: &mut [Human],
    vehicles: &mut [Vehicle],
    helos: &mut [EnemyHelo],
    collapses: &mut Vec<CollapseEvent>,
) -> Vec<DetonationEvent> {
    let mut dets = Vec::new();
    let mut i = arcs.len();
    while i > 0 {
        i -= 1;
        let hit = {
            let a = &mut arcs[i];
            a.t += dt;
            let p = a.pos();
            a.t >= a.t_total || p[1] <= terrain.surf_h(p[0], p[2]) + 0.2
        };
        if hit {
            let a = arcs.swap_remove(i);
            dets.push(apply_detonation(
                a.tx, a.ty, a.tz,
                a.blast_r, a.dmg, a.vdmg, a.bdmg, a.shake, a.flash,
                terrain, structures, humans, vehicles, helos, collapses,
            ));
        }
    }
    dets
}

/// Step incoming SAM missiles toward gunship or flare decoy (`index.html:15370-15399`).
/// Returns the number of SAMs that hit the aircraft (not spoofed by flares).
pub fn step_sams(sams: &mut Vec<EnemySam>, dt: f32, plane_pos: [f32; 3]) -> u32 {
    let mut hits = 0u32;
    let mut i = sams.len();
    while i > 0 {
        i -= 1;
        let done = {
            let s = &mut sams[i];
            s.t += dt;
            let k = s.t / s.dur.max(0.5);
            let tgt = s.decoy.unwrap_or(plane_pos);
            let e = (dt * (0.4 + k * 3.0)).min(1.0);
            let dx = tgt[0] - s.x;
            let dy = tgt[1] - s.y;
            let dz = tgt[2] - s.z;
            let d = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0);
            let sp = 120.0 + k * 380.0;
            s.vx += ((dx / d) * sp - s.vx) * e;
            s.vy += ((dy / d) * sp - s.vy) * e;
            s.vz += ((dz / d) * sp - s.vz) * e;
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            s.z += s.vz * dt;
            s.t >= s.dur
        };
        if done {
            let s = sams.swap_remove(i);
            if s.decoy.is_none() {
                hits += 1;
            }
        }
    }
    hits
}
