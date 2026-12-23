//! Pure Rust entity state and AI ported from `assets/index.html:12171-14093`,
//! `16595-17660` and `12496-12605`.
//!
//! Phase 1A implements the infantry small-arms loop: `EWEAP` cadence/hit model,
//! friendly return fire, zombie melee, SAM teams, and vehicle/helicopter movement.
//! Vehicles and the Hind are still the Phase 1A/1B bridge until their full JS logic
//! lands in `combat`/`entities` next.

use crate::constants::DIFFS;
use crate::enemy_weapons::{self, EnemyWeaponSpec};
use crate::terrain::{SeedRng, Terrain};

pub const SQUAD_N: usize = 12;
pub const SAM_CEILING: f32 = 2100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Team {
    Friendly,
    Enemy,
    Civilian,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HumanRole {
    Rifle,
    Rpg,
    Sam,
    Mg,
    ZombieWalker,
    ZombieRunner,
    ZombieBrute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HumanState {
    Idle,
    Advance,
    Engage,
    Aim,
    Cover,
    Flee,
    Charge,
}

#[derive(Debug, Clone, Copy)]
pub struct FireEvent {
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub visible: bool,
    pub color: [f32; 3],
    pub heavy: bool,
    pub len: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum InfantryEvent {
    Fire(FireEvent),
    SamLaunch { x: f32, y: f32, z: f32 },
}

#[derive(Debug, Clone, Copy, Default)]
pub struct InfantryOutcome {
    pub friendly_kia: u32,
    pub enemy_kia: u32,
}

#[derive(Debug, Clone)]
pub struct Human {
    pub id: u32,
    pub team: Team,
    pub role: HumanRole,
    pub state: HumanState,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub scale: f32,
    pub heat: f32,
    pub alive: bool,
    pub wave: u16,
    pub suppress: f32,
    pub atk_cd: f32,
    pub atk_dmg: f32,
    pub melee_cd: f32,
    pub flee_from: [f32; 2],
    pub state_t: f32,
    pub roof: bool,
    /// EWEAP key for enemy small-arms AI; `"sam"` for a SAM team, `"rifle"` for friendlies.
    pub gun: &'static str,
    pub fire_cd: f32,
    pub burst: i16,
    pub bursts: i16,
    pub round_counter: u32,
    pub sam_t: f32,
    pub sam_fired: bool,
}

impl Human {
    pub fn is_zombie(&self) -> bool {
        matches!(self.role, HumanRole::ZombieWalker | HumanRole::ZombieRunner | HumanRole::ZombieBrute)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn_soldier(
        id: u32,
        team: Team,
        role: HumanRole,
        gun: &'static str,
        x: f32,
        z: f32,
        terrain: &Terrain,
        diff: usize,
        wave: u16,
    ) -> Self {
        let d = &DIFFS[diff.min(DIFFS.len() - 1)];
        let max_hp = match team {
            Team::Friendly => d.friendly_hp,
            Team::Enemy => {
                if role == HumanRole::Sam {
                    90.0
                } else {
                    100.0
                }
            }
            Team::Civilian => 60.0,
        };
        Self {
            id,
            team,
            role,
            state: if team == Team::Enemy { HumanState::Advance } else { HumanState::Idle },
            x,
            y: terrain.ground_h(x, z),
            z,
            vx: 0.0,
            vz: 0.0,
            yaw: 0.0,
            hp: max_hp,
            max_hp,
            speed: 3.1,
            scale: 1.0,
            heat: if team == Team::Friendly { 1.05 } else { 0.92 },
            alive: true,
            wave,
            suppress: 0.0,
            atk_cd: 0.5,
            atk_dmg: if role == HumanRole::Rpg { 18.0 } else { 6.0 },
            melee_cd: 0.0,
            flee_from: [0.0; 2],
            state_t: 0.0,
            roof: false,
            gun,
            // JS uses fr(1, 3) at construction; derive from id for deterministic startup.
            fire_cd: 1.0 + (id % 7) as f32 * 0.27,
            burst: 0,
            bursts: 0,
            round_counter: 0,
            sam_t: 0.0,
            sam_fired: false,
        }
    }

    pub fn with_state(mut self, state: HumanState) -> Self {
        self.state = state;
        self
    }

    pub fn with_hp_mult(mut self, mult: f32) -> Self {
        self.max_hp *= mult;
        self.hp = self.max_hp;
        self
    }

    pub fn spawn_zombie(
        id: u32,
        role: HumanRole,
        wave: u16,
        x: f32,
        z: f32,
        terrain: &Terrain,
        rng: &mut SeedRng,
    ) -> Self {
        let n = wave as f32;
        let (hp, speed, dmg, cd, scale, heat) = match role {
            HumanRole::ZombieRunner => (45.0 + n * 5.0, rng.range(4.2, 5.2), 7.0, 0.8, rng.range(0.92, 1.0), 0.95),
            HumanRole::ZombieBrute => (520.0 + n * 40.0, rng.range(1.1, 1.5), 26.0, 1.6, rng.range(1.28, 1.38), 1.15),
            _ => (55.0 + n * 7.0, rng.range(1.3, 2.6), 9.0, 1.1, rng.range(0.95, 1.05), 0.85),
        };
        Self {
            id,
            team: Team::Enemy,
            role,
            state: HumanState::Charge,
            x,
            y: terrain.ground_h(x, z),
            z,
            vx: 0.0,
            vz: 0.0,
            yaw: 0.0,
            hp,
            max_hp: hp,
            speed,
            scale,
            heat,
            alive: true,
            wave,
            suppress: 0.0,
            atk_cd: 0.0,
            atk_dmg: dmg,
            melee_cd: cd,
            flee_from: [0.0; 2],
            state_t: 0.0,
            roof: false,
            gun: "zombie",
            fire_cd: 0.0,
            burst: 0,
            bursts: 0,
            round_counter: 0,
            sam_t: 0.0,
            sam_fired: false,
        }
    }

    /// `Human.muzzle()` at `assets/index.html:13006`.
    pub fn muzzle(&self) -> [f32; 3] {
        let s = self.yaw.sin();
        let c = self.yaw.cos();
        [self.x + s * 0.8 - c * 0.05, self.y + 1.38, self.z + c * 0.8 + s * 0.05]
    }

    /// Returns true if this damage call killed the entity.
    pub fn damage(&mut self, amount: f32) -> bool {
        if !self.alive {
            return false;
        }
        self.hp -= amount;
        if self.hp <= 0.0 {
            self.hp = 0.0;
            self.alive = false;
            true
        } else {
            false
        }
    }

    pub fn enemy_weapon(&self) -> &'static EnemyWeaponSpec {
        enemy_weapons::by_key(self.gun)
    }
}

#[derive(Debug, Clone, Copy)]
struct TargetSnap {
    id: u32,
    x: f32,
    y: f32,
    z: f32,
    state: HumanState,
    d: f32,
}

fn nearest_target(humans: &[Human], team: Team, x: f32, z: f32, max_d: f32) -> Option<TargetSnap> {
    let mut best: Option<TargetSnap> = None;
    let max2 = max_d * max_d;
    for e in humans {
        if !e.alive || e.team != team || e.is_zombie() && team == Team::Enemy {
            continue;
        }
        let dx = e.x - x;
        let dz = e.z - z;
        let d2 = dx * dx + dz * dz;
        if d2 < max2 && best.map_or(true, |b| d2 < b.d * b.d) {
            best = Some(TargetSnap { id: e.id, x: e.x, y: e.y, z: e.z, state: e.state, d: d2.sqrt() });
        }
    }
    best
}

fn rand_range(rng: &mut SeedRng, a: f32, b: f32) -> f32 {
    a + (b - a) * rng.next_f32()
}

fn rand_int_inclusive(rng: &mut SeedRng, a: i32, b: i32) -> i32 {
    if b <= a {
        return a;
    }
    a + (rng.next_f32() * (b - a + 1) as f32).floor() as i32
}

fn target_in_cover(t: &TargetSnap) -> bool {
    matches!(t.state, HumanState::Cover | HumanState::Aim)
}

fn target_moving(t: &TargetSnap) -> bool {
    matches!(t.state, HumanState::Advance | HumanState::Flee | HumanState::Charge)
}

/// Port of `shootAt` (`assets/index.html:13023-13071`). Resolves hit chance at fire
/// time, adds a missed-round offset, updates target suppression, and optionally emits
/// a tracer (every Nth round per `W.every`). Damage is applied by the caller after the
/// entity pass so no slice is mutated twice.
#[allow(clippy::too_many_arguments)]
fn shoot_at(
    rng: &mut SeedRng,
    shooter_id: u32,
    shooter_team: Team,
    round_counter: &mut u32,
    m: [f32; 3],
    tgt: &TargetSnap,
    hit_chance: f32,
    dmg: f32,
    target_id_opt: Option<u32>,
    heavy: bool,
    every: u8,
    col: [f32; 3],
    events: &mut Vec<InfantryEvent>,
    pending_hits: &mut Vec<(Option<u32>, f32)>,
) -> bool {
    let hit = rng.next_f32() < hit_chance;
    let d = ((tgt.x - m[0]).powi(2) + (tgt.z - m[2]).powi(2)).sqrt();
    let miss = if hit { 0.4 } else { rand_range(rng, 1.5, 6.0) * (d / 100.0 + 0.5) };
    let ex = tgt.x + rand_range(rng, -miss, miss);
    let ez = tgt.z + rand_range(rng, -miss, miss);
    let ey = if hit { tgt.y + 1.0 } else { tgt.y + 1.0 + rand_range(rng, -1.2, 1.2) };
    let len = ((ex - m[0]).powi(2) + (ey - m[1]).powi(2) + (ez - m[2]).powi(2)).sqrt().max(1.0);
    *round_counter = round_counter.wrapping_add(1);
    let every = every.max(1) as u32;
    let visible = *round_counter % every == 0;
    if visible {
        events.push(InfantryEvent::Fire(FireEvent {
            from: m,
            to: [ex, ey, ez],
            visible: true,
            color: col,
            heavy,
            len: if heavy { 14.0 } else { 9.0 },
        }));
    }
    let _ = (shooter_id, shooter_team, len);
    if let Some(id) = target_id_opt {
        if hit {
            pending_hits.push((Some(id), dmg));
        }
    }
    hit
}

fn apply_pending_hits(humans: &mut [Human], pending: &[(Option<u32>, f32)]) -> InfantryOutcome {
    let mut out = InfantryOutcome::default();
    for &(target, dmg) in pending {
        let Some(id) = target else { continue };
        if let Some(t) = humans.iter_mut().find(|h| h.id == id) {
            if t.damage(dmg) {
                match t.team {
                    Team::Friendly => out.friendly_kia += 1,
                    Team::Enemy => out.enemy_kia += 1,
                    Team::Civilian => {}
                }
            }
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn enemy_fire(
    rng: &mut SeedRng,
    h: &mut Human,
    tgt: &TargetSnap,
    diff_idx: usize,
    events: &mut Vec<InfantryEvent>,
    pending: &mut Vec<(Option<u32>, f32)>,
) {
    let w = h.enemy_weapon();
    let d = &DIFFS[diff_idx.min(DIFFS.len() - 1)];
    let acc = ((1.0 - tgt.d / (w.range * 1.15)).max(0.0)
        * 0.095
        * w.acc
        * d.enemy_acc
        * if target_in_cover(tgt) { 0.55 } else { 1.0 }
        * if h.suppress > 0.0 { 0.35 } else { 1.0 }
        * if target_moving(tgt) { 0.75 } else { 1.0 })
    .clamp(0.002, 0.22);
    let m = h.muzzle();
    if w.pellets > 0 {
        for _ in 0..w.pellets {
            let hit_chance = acc / w.pellets as f32 * 1.8;
            let dmg = rand_range(rng, w.dmg[0], w.dmg[1]) / w.pellets as f32 * 2.2;
            shoot_at(
                rng, h.id, h.team, &mut h.round_counter, m, tgt, hit_chance, dmg, Some(tgt.id),
                false, w.every, w.col, events, pending,
            );
        }
    } else {
        let dmg = rand_range(rng, w.dmg[0], w.dmg[1]);
        shoot_at(
            rng, h.id, h.team, &mut h.round_counter, m, tgt, acc, dmg, Some(tgt.id),
            w.heavy, w.every, w.col, events, pending,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn enemy_step(
    humans: &mut [Human],
    i: usize,
    dt: f32,
    diff_idx: usize,
    obj_x: f32,
    obj_z: f32,
    terrain: &Terrain,
    rng: &mut SeedRng,
    events: &mut Vec<InfantryEvent>,
    pending: &mut Vec<(Option<u32>, f32)>,
) {
    // Snapshot target before taking a mutable borrow of `humans[i]`.
    let target = nearest_target(humans, Team::Friendly, humans[i].x, humans[i].z, 620.0);
    let h = &mut humans[i];
    let w = h.enemy_weapon();
    let Some(tgt) = target else {
        // No friendlies in sight: keep closing on the objective like `advance`.
        let dx = obj_x - h.x;
        let dz = obj_z - h.z;
        let d = (dx * dx + dz * dz).sqrt();
        if d > 25.0 {
            move_human(h, h.x + dx / d * 18.0, h.z + dz / d * 18.0, h.speed, dt, terrain);
            h.state = HumanState::Advance;
        } else {
            h.state = HumanState::Idle;
        }
        return;
    };

    let band_hi = w.range.min(w.band[1] * 1.15).max(w.band[0] + 4.0);
    if tgt.d > band_hi {
        h.state = HumanState::Advance;
        let sp = if w.rush { h.speed * 1.9 } else { h.speed };
        let step = (tgt.d - band_hi * 0.92).min(sp * dt * 2.0);
        if step > 0.01 {
            let nx = h.x + (tgt.x - h.x) / tgt.d * step;
            let nz = h.z + (tgt.z - h.z) / tgt.d * step;
            move_human(h, nx, nz, sp, dt, terrain);
        }
        return;
    }

    h.state = HumanState::Engage;
    h.yaw = (tgt.x - h.x).atan2(tgt.z - h.z);
    if h.fire_cd > 0.0 {
        return;
    }
    if h.burst <= 0 {
        let b = rand_int_inclusive(rng, w.burst[0] as i32, w.burst[1] as i32).max(1);
        h.burst = b as i16;
    }
    enemy_fire(rng, h, &tgt, diff_idx, events, pending);
    h.burst -= 1;
    if h.burst > 0 {
        h.fire_cd = w.gap * rand_range(rng, 0.85, 1.2);
    } else {
        h.fire_cd = rand_range(rng, w.cd[0], w.cd[1]);
        // Occasional magazine/reload pause (JS `reloadT`, 22% of bursts).
        if rng.next_f32() < 0.22 {
            h.fire_cd += rand_range(rng, 2.2, 3.8) * if w.heavy { 1.5 } else { 1.0 };
        }
        h.bursts -= 1;
    }
}

fn friendly_step(
    humans: &mut [Human],
    i: usize,
    dt: f32,
    terrain: &Terrain,
    rng: &mut SeedRng,
    events: &mut Vec<InfantryEvent>,
    pending: &mut Vec<(Option<u32>, f32)>,
) {
    let target = nearest_target(humans, Team::Enemy, humans[i].x, humans[i].z, 290.0);
    let h = &mut humans[i];
    let Some(tgt) = target else {
        h.state = HumanState::Idle;
        h.vx = 0.0;
        h.vz = 0.0;
        return;
    };
    h.yaw = (tgt.x - h.x).atan2(tgt.z - h.z);
    if tgt.d > 235.0 {
        h.state = HumanState::Advance;
        let nx = h.x + (tgt.x - h.x) / tgt.d * h.speed * dt;
        let nz = h.z + (tgt.z - h.z) / tgt.d * h.speed * dt;
        move_human(h, nx, nz, h.speed, dt, terrain);
    } else {
        h.state = HumanState::Engage;
        h.vx = 0.0;
        h.vz = 0.0;
    }
    if h.fire_cd > 0.0 || tgt.d > 270.0 {
        return;
    }
    if h.burst <= 0 {
        h.burst = rand_int_inclusive(rng, 2, 4).max(1) as i16;
    }
    let mut chance = 0.1 * (1.0 - tgt.d / 270.0) * if target_in_cover(&tgt) { 0.6 } else { 1.0 };
    chance = chance.clamp(0.01, 0.11);
    let dmg = rand_range(rng, 30.0, 60.0);
    let m = h.muzzle();
    shoot_at(
        rng, h.id, h.team, &mut h.round_counter, m, &tgt, chance, dmg, Some(tgt.id),
        false, 3, [0.6, 1.0, 0.55], events, pending,
    );
    h.burst -= 1;
    h.fire_cd = if h.burst > 0 { 0.14 } else { rand_range(rng, 1.0, 2.4) };
}

fn move_human(h: &mut Human, nx: f32, nz: f32, speed: f32, dt: f32, terrain: &Terrain) {
    if terrain.too_deep(h.x, h.z, nx, nz) {
        return;
    }
    let dx = nx - h.x;
    let dz = nz - h.z;
    let d = (dx * dx + dz * dz).sqrt();
    if d > 1e-4 {
        h.vx = dx / d * speed;
        h.vz = dz / d * speed;
        h.yaw = dx.atan2(dz);
    }
    h.x = nx;
    h.z = nz;
    h.y = terrain.ground_h(nx, nz);
    let _ = dt;
}

/// Step all humans. Returns visual events (tracers, SAM launches) and casualty counts.
///
/// Mirrors `Human.update` → `friendlyAI`/`enemyAI`/`zombieAI`/`samAI`
/// (`assets/index.html:13126-14093`, `17535-17660`) at gameplay-relevant fidelity.
#[allow(clippy::too_many_arguments)]
pub fn step_humans(
    humans: &mut [Human],
    dt: f32,
    diff_idx: usize,
    obj_x: f32,
    obj_z: f32,
    plane_pos: [f32; 3],
    terrain: &Terrain,
    rng: &mut SeedRng,
) -> (Vec<InfantryEvent>, InfantryOutcome) {
    let mut events = Vec::new();
    let mut pending: Vec<(Option<u32>, f32)> = Vec::new();

    for i in 0..humans.len() {
        if !humans[i].alive {
            continue;
        }
        humans[i].suppress = (humans[i].suppress - dt).max(0.0);
        humans[i].atk_cd = (humans[i].atk_cd - dt).max(0.0);
        humans[i].fire_cd -= dt;

        let team = humans[i].team;
        if humans[i].is_zombie() {
            // Zombie chase + bite: nearest living friendly, melee within 1.45m.
            let target = nearest_target(humans, Team::Friendly, humans[i].x, humans[i].z, 4000.0);
            let h = &mut humans[i];
            let Some(tgt) = target else { continue };
            let reach = if h.role == HumanRole::ZombieBrute { 1.9 } else { 1.45 };
            if tgt.d <= reach {
                h.yaw = (tgt.x - h.x).atan2(tgt.z - h.z);
                h.vx = 0.0;
                h.vz = 0.0;
                if h.atk_cd <= 0.0 {
                    h.atk_cd = h.melee_cd;
                    pending.push((Some(tgt.id), h.atk_dmg));
                }
            } else {
                let step = h.speed * dt;
                let nx = h.x + (tgt.x - h.x) / tgt.d * step;
                let nz = h.z + (tgt.z - h.z) / tgt.d * step;
                move_human(h, nx, nz, h.speed, dt, terrain);
                h.state = HumanState::Charge;
            }
            continue;
        }

        match team {
            Team::Enemy => {
                if humans[i].gun == "sam" {
                    sam_step(humans, i, dt, obj_x, obj_z, plane_pos, terrain, rng, &mut events);
                } else {
                    enemy_step(humans, i, dt, diff_idx, obj_x, obj_z, terrain, rng, &mut events, &mut pending);
                }
            }
            Team::Friendly => {
                friendly_step(humans, i, dt, terrain, rng, &mut events, &mut pending);
            }
            Team::Civilian => {}
        }
    }

    let outcome = apply_pending_hits(humans, &pending);
    (events, outcome)
}

/// Port of `samAI` (`assets/index.html:13445-13497`): move to a nearby hold spot,
/// aim at the gunship, launch after 3.8 s, then flee and revert to an AK.
#[allow(clippy::too_many_arguments)]
fn sam_step(
    humans: &mut [Human],
    i: usize,
    dt: f32,
    obj_x: f32,
    obj_z: f32,
    plane_pos: [f32; 3],
    terrain: &Terrain,
    rng: &mut SeedRng,
    events: &mut Vec<InfantryEvent>,
) {
    let h = &mut humans[i];
    if h.state == HumanState::Aim {
        h.vx = 0.0;
        h.vz = 0.0;
        h.yaw = (plane_pos[0] - h.x).atan2(plane_pos[2] - h.z);
        if plane_pos[1] >= SAM_CEILING {
            h.sam_t += dt;
            if h.sam_t > 12.0 {
                h.state = HumanState::Flee;
                h.state_t = 5.0;
                h.flee_from = [h.x + rand_range(rng, -5.0, 5.0), h.z + rand_range(rng, -5.0, 5.0)];
                h.gun = "ak";
                h.sam_t = 0.0;
            }
            return;
        }
        h.sam_t += dt;
        if h.sam_t > 3.8 && !h.sam_fired {
            h.sam_fired = true;
            events.push(InfantryEvent::SamLaunch { x: h.x, y: h.y + 1.4, z: h.z });
            h.state = HumanState::Flee;
            h.state_t = 4.0;
            h.flee_from = [h.x + rand_range(rng, -5.0, 5.0), h.z + rand_range(rng, -5.0, 5.0)];
            h.gun = "ak";
            h.sam_t = 0.0;
        }
        return;
    }
    if h.state == HumanState::Flee {
        h.state_t -= dt;
        let dx = h.x - h.flee_from[0];
        let dz = h.z - h.flee_from[1];
        let d = (dx * dx + dz * dz).sqrt().max(1.0);
        let nx = h.x + dx / d * h.speed * dt;
        let nz = h.z + dz / d * h.speed * dt;
        move_human(h, nx, nz, h.speed, dt, terrain);
        if h.state_t <= 0.0 {
            h.state = HumanState::Idle;
        }
        return;
    }
    // Idle/advance/maneuver in JS: shuffle to a nearby spot, then go to `aim`.
    let dx = obj_x - h.x;
    let dz = obj_z - h.z;
    let d = (dx * dx + dz * dz).sqrt();
    if d > 90.0 && d > 1.0 {
        let nx = h.x + dx / d * 3.8 * dt;
        let nz = h.z + dz / d * 3.8 * dt;
        move_human(h, nx, nz, 3.8, dt, terrain);
    } else {
        h.state = HumanState::Aim;
        h.sam_t = 0.0;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VehicleKind {
    Technical,
    Truck,
    Tanker,
    Apc,
    Bmp,
    Tank,
    Aa,
    Zsu,
    Howitzer,
    LandingCraft,
}

impl VehicleKind {
    /// Armor tier index matching `WeaponSpec::vdmg[armor]` (0 = soft, 1 = light, 2 = heavy).
    pub fn armor_tier(self) -> usize {
        match self {
            Self::Technical | Self::Truck | Self::Tanker | Self::Aa | Self::Howitzer | Self::LandingCraft => 0,
            Self::Apc | Self::Bmp | Self::Zsu => 1,
            Self::Tank => 2,
        }
    }

    pub fn base_hp(self) -> f32 {
        match self {
            Self::Technical => 220.0,
            Self::Truck | Self::Aa | Self::Howitzer => 280.0,
            Self::Tanker => 190.0,
            Self::Apc | Self::Zsu => 560.0,
            Self::Bmp => 620.0,
            Self::Tank => 1200.0,
            Self::LandingCraft => 480.0,
        }
    }

    pub fn half_len(self) -> f32 {
        match self {
            Self::Tanker | Self::Truck | Self::LandingCraft => 5.5,
            Self::Tank | Self::Bmp | Self::Apc => 4.2,
            _ => 3.2,
        }
    }

    pub fn score_value(self) -> u32 {
        match self {
            Self::Tank => 600,
            Self::Bmp | Self::Apc | Self::Zsu => 350,
            Self::Howitzer | Self::Aa | Self::LandingCraft => 300,
            Self::Tanker => 250,
            Self::Technical | Self::Truck => 150,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Vehicle {
    pub id: u32,
    pub team: Team,
    pub kind: VehicleKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub alive: bool,
    pub wave: u16,
    pub fire_cd: f32,
    pub burning: bool,
}

impl Vehicle {
    pub fn spawn(id: u32, team: Team, kind: VehicleKind, x: f32, z: f32, terrain: &Terrain, wave: u16) -> Self {
        let hp = kind.base_hp();
        Self {
            id,
            team,
            kind,
            x,
            y: terrain.surf_h(x, z),
            z,
            vx: 0.0,
            vz: 0.0,
            yaw: 0.0,
            hp,
            max_hp: hp,
            alive: true,
            wave,
            fire_cd: 2.5,
            burning: false,
        }
    }

    pub fn damage(&mut self, amount: f32) -> bool {
        if !self.alive {
            return false;
        }
        self.hp -= amount;
        if self.hp < self.max_hp * 0.45 {
            self.burning = true;
        }
        if self.hp <= 0.0 {
            self.hp = 0.0;
            self.alive = false;
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone)]
pub struct EnemyHelo {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub alive: bool,
    pub wave: u16,
    pub orbit_ang: f32,
}

impl EnemyHelo {
    pub fn spawn_hind(id: u32, cx: f32, cz: f32, terrain: &Terrain, wave: u16) -> Self {
        let r = 380.0;
        let x = cx + r;
        let z = cz;
        let y = terrain.ground_h(x, z) + 88.0;
        Self {
            id,
            x,
            y,
            z,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            yaw: 0.0,
            hp: 950.0,
            max_hp: 950.0,
            alive: true,
            wave,
            orbit_ang: 0.0,
        }
    }

    pub fn damage(&mut self, amount: f32) -> bool {
        if !self.alive {
            return false;
        }
        self.hp -= amount;
        if self.hp <= 0.0 {
            self.hp = 0.0;
            self.alive = false;
            true
        } else {
            false
        }
    }

    pub fn step(&mut self, dt: f32, target_x: f32, target_z: f32, terrain: &Terrain) {
        if !self.alive {
            return;
        }
        let r = 360.0;
        self.orbit_ang += dt * 0.14;
        let nx = target_x + self.orbit_ang.cos() * r;
        let nz = target_z + self.orbit_ang.sin() * r;
        let ny = terrain.ground_h(nx, nz) + 85.0 + (self.orbit_ang * 2.0).sin() * 10.0;
        self.vx = (nx - self.x) / dt.max(0.001);
        self.vy = (ny - self.y) / dt.max(0.001);
        self.vz = (nz - self.z) / dt.max(0.001);
        self.x = nx;
        self.y = ny;
        self.z = nz;
        self.yaw = self.vz.atan2(self.vx);
    }
}

/// Step ground vehicles slowly toward the combat area (Phase 1A bridge; full vehicle
/// weapon/crew logic replaces this in Phase 1B).
pub fn step_vehicles(vehicles: &mut [Vehicle], dt: f32, obj_x: f32, obj_z: f32, terrain: &Terrain) {
    for v in vehicles.iter_mut() {
        if !v.alive || v.team != Team::Enemy {
            continue;
        }
        v.fire_cd = (v.fire_cd - dt).max(0.0);
        let dx = obj_x - v.x;
        let dz = obj_z - v.z;
        let d = (dx * dx + dz * dz).sqrt();
        let stop_r = match v.kind {
            VehicleKind::Howitzer => 240.0,
            VehicleKind::Tank | VehicleKind::Zsu | VehicleKind::Aa => 130.0,
            _ => 65.0,
        };
        if d > stop_r {
            let sp = match v.kind {
                VehicleKind::Technical | VehicleKind::Truck => 7.5,
                VehicleKind::Apc | VehicleKind::Bmp => 5.5,
                VehicleKind::Tank => 4.2,
                VehicleKind::LandingCraft => 6.0,
                _ => 4.8,
            };
            let nx = v.x + (dx / d) * sp * dt;
            let nz = v.z + (dz / d) * sp * dt;
            v.vx = (dx / d) * sp;
            v.vz = (dz / d) * sp;
            v.x = nx;
            v.z = nz;
            v.y = terrain.surf_h(nx, nz);
            v.yaw = dz.atan2(dx);
        } else {
            v.vx = 0.0;
            v.vz = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::MAPS;

    #[test]
    fn enemy_wave_mix_can_hit_and_kill_friendlies() {
        let terrain = Terrain::new(MAPS[0]);
        let mut rng = SeedRng::new(7);
        let mut humans = Vec::new();
        let id = 1;
        // Close-range hostile PKM and one friendly target.
        let mut enemy = Human::spawn_soldier(id, Team::Enemy, HumanRole::Mg, "pkm", 0.0, 0.0, &terrain, 1, 1);
        enemy.x = 0.0;
        enemy.z = 0.0;
        enemy.fire_cd = 0.0;
        let f = Human::spawn_soldier(id + 1, Team::Friendly, HumanRole::Rifle, "rifle", 0.0, 40.0, &terrain, 1, 0);
        humans.push(enemy);
        humans.push(f);
        let mut any = false;
        for _ in 0..2000 {
            humans[0].fire_cd = 0.0;
            let (ev, out) = step_humans(&mut humans, 0.05, 1, 0.0, 0.0, [0.0, 1000.0, 0.0], &terrain, &mut rng);
            if !ev.is_empty() {
                any = true;
            }
            if out.friendly_kia > 0 {
                assert!(!humans[1].alive);
                assert!(any);
                return;
            }
        }
        panic!("PKM never killed the friendly at 40m");
    }

    #[test]
    fn sam_team_launches_after_lock_and_flees() {
        let terrain = Terrain::new(MAPS[0]);
        let mut rng = SeedRng::new(11);
        let mut h = Human::spawn_soldier(1, Team::Enemy, HumanRole::Sam, "sam", 0.0, 0.0, &terrain, 1, 1);
        h.state = HumanState::Aim;
        let mut humans = vec![h];
        let mut launched = false;
        for _ in 0..100 {
            let (ev, _) = step_humans(&mut humans, 0.1, 1, 0.0, 0.0, [100.0, 300.0, 100.0], &terrain, &mut rng);
            if ev.iter().any(|e| matches!(e, InfantryEvent::SamLaunch { .. })) {
                launched = true;
                break;
            }
        }
        assert!(launched);
        assert_eq!(humans[0].gun, "ak");
        assert_eq!(humans[0].state, HumanState::Flee);
    }

    #[test]
    fn zombies_charge_and_bite() {
        let terrain = Terrain::new(MAPS[0]);
        let mut rng = SeedRng::new(3);
        let z = Human::spawn_zombie(1, HumanRole::ZombieWalker, 1, 0.0, 0.0, &terrain, &mut rng);
        let f = Human::spawn_soldier(2, Team::Friendly, HumanRole::Rifle, "rifle", 0.0, 2.0, &terrain, 1, 0);
        let mut humans = vec![z, f];
        let start_hp = humans[1].hp;
        for _ in 0..20 {
            step_humans(&mut humans, 0.05, 1, 0.0, 0.0, [0.0, 1000.0, 0.0], &terrain, &mut rng);
        }
        assert!(humans[1].hp < start_hp, "zombie should have bitten the friendly");
    }
}
