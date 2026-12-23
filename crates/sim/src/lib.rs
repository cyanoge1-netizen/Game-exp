//! Platform-agnostic simulation core for Spectre Overwatch.
//! Zero GPU or Android dependencies so `cargo test -p spectre-sim` runs on Linux.

pub mod combat;
pub mod constants;
pub mod director;
pub mod enemy_weapons;
pub mod entities;
pub mod fx;
pub mod leaderboard;
pub mod maps;
pub mod ordnance;
pub mod progression;
pub mod special_weapons;
pub mod structures;
pub mod terrain;
pub mod waves;
pub mod weapons;

use std::time::Duration;

use combat::{apply_detonation, step_arcs, step_guided, step_sams, ArcRound, EnemySam, GuidedRound};
use constants::{
    zoom_fov_deg, AIRCRAFT, AIM_MAX_RADIUS, DEMO_FPS_CAP, FIXED_DT_CAP_SECS, MAPS,
    ORBIT_R_MAX_MULT, ORBIT_R_MIN_MULT, ORBIT_SLEW_SPEED, SIM_FIXED_DT_SECS, WeaponKind,
    WeaponSpec,
};
use director::Director;
use entities::{
    step_humans, step_vehicles, EnemyHelo, Human, HumanRole, InfantryEvent, Team, Vehicle, SQUAD_N,
};
use fx::FxWorld;
use glam::{Mat4, Vec3};
use maps::{generate_lots, MAPS_FULL};
use ordnance::{loadout_for, loadout_weapon};
use progression::LockerSave;
use serde::{Deserialize, Serialize};
use structures::{CollapseEvent, StructureWorld};
use terrain::{SeedRng, Terrain};
use waves::{GameModeKind, WaveDirector};
use weapons::WeaponState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameState {
    Brief,
    Play,
    Pause,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum SensorMode {
    WhiteHot = 0,
    BlackHot = 1,
    Tv = 2,
}

impl SensorMode {
    pub fn next(self) -> Self {
        match self {
            Self::WhiteHot => Self::BlackHot,
            Self::BlackHot => Self::Tv,
            Self::Tv => Self::WhiteHot,
        }
    }

    pub fn is_thermal(self) -> bool {
        !matches!(self, Self::Tv)
    }

    pub fn as_f32(self) -> f32 {
        self as u8 as f32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FpsCap {
    Fps30,
    Fps60,
    Unlimited,
}

impl Default for FpsCap {
    fn default() -> Self {
        Self::Fps60
    }
}

impl FpsCap {
    pub fn target_hz(self) -> Option<u32> {
        match self {
            Self::Fps30 => Some(30),
            Self::Fps60 => Some(60),
            Self::Unlimited => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FramePacer {
    pub cap: FpsCap,
    pub accumulator: f32,
    pub last_render_accum: f32,
    pub dirty_while_paused: bool,
    jitter_tolerance: Duration,
}

impl FramePacer {
    pub fn new(cap: FpsCap) -> Self {
        Self {
            cap,
            accumulator: 0.0,
            last_render_accum: 0.0,
            dirty_while_paused: true,
            jitter_tolerance: Duration::from_micros(1200),
        }
    }

    pub fn on_state_change(&mut self, _next: GameState) {
        self.dirty_while_paused = true;
        self.accumulator = 0.0;
    }

    pub fn on_resize(&mut self) {
        self.dirty_while_paused = true;
    }

    pub fn begin_frame(&mut self, state: GameState, raw_dt: f32) -> (bool, Option<Duration>) {
        if state == GameState::Pause {
            if self.dirty_while_paused {
                self.dirty_while_paused = false;
                return (true, None);
            }
            return (false, Some(Duration::from_millis(33)));
        }
        let effective_hz = match state {
            GameState::Brief | GameState::End => Some(DEMO_FPS_CAP),
            GameState::Play => self.cap.target_hz(),
            GameState::Pause => unreachable!(),
        };
        let Some(hz) = effective_hz else {
            return (true, None);
        };
        let frame_period = 1.0 / hz as f32;
        self.last_render_accum += raw_dt;
        let tol = self.jitter_tolerance.as_secs_f32();
        if self.last_render_accum + tol >= frame_period {
            self.last_render_accum = (self.last_render_accum - frame_period).clamp(0.0, frame_period);
            (true, None)
        } else {
            let rem = (frame_period - self.last_render_accum).max(0.0);
            (false, Some(Duration::from_secs_f32(rem)))
        }
    }

    pub fn advance_sim(&mut self, raw_dt: f32) -> u32 {
        let clamped = raw_dt.clamp(0.0, FIXED_DT_CAP_SECS);
        self.accumulator += clamped;
        let mut steps = 0u32;
        const MAX_STEPS: u32 = 4;
        while self.accumulator >= SIM_FIXED_DT_SECS && steps < MAX_STEPS {
            self.accumulator -= SIM_FIXED_DT_SECS;
            steps += 1;
        }
        steps
    }
}

#[derive(Debug, Clone)]
pub struct OrbitState {
    pub cx: f32,
    pub cz: f32,
    pub tcx: f32,
    pub tcz: f32,
    pub radius: f32,
    pub alt: f32,
    pub angle: f32,
    pub aim_x: f32,
    pub aim_z: f32,
    pub fov_rad: f32,
    pub shake: f32,
    pub recoil: f32,
}

impl OrbitState {
    pub fn for_airframe(ac_idx: usize) -> Self {
        let ac = &AIRCRAFT[ac_idx.min(AIRCRAFT.len() - 1)];
        Self {
            cx: 0.0,
            cz: 0.0,
            tcx: 0.0,
            tcz: 0.0,
            radius: ac.orbit_r,
            alt: ac.alt,
            angle: 0.6,
            aim_x: 40.0,
            aim_z: 60.0,
            fov_rad: (16.0_f32).to_radians(),
            shake: 0.0,
            recoil: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CameraFrame {
    pub pos: Vec3,
    pub target: Vec3,
    pub fwd: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub dist: f32,
    pub fov_rad: f32,
    pub dep_rad: f32,
    pub view: Mat4,
    pub proj: Mat4,
    pub vp: Mat4,
}

#[derive(Debug, Clone, Default)]
pub struct InputState {
    pub slew_dx_px: f32,
    pub slew_dy_px: f32,
    pub firing: bool,
    pub viewport_h_px: f32,
    pub sensitivity: f32,
}

#[derive(Debug, Clone)]
pub struct SimWorld {
    pub state: GameState,
    pub time: f32,
    pub time_scale: f32,
    pub map_idx: usize,
    pub diff_idx: usize,
    pub ac_idx: usize,
    pub weapon_idx: usize,
    pub zoom_idx: usize,
    pub mode: SensorMode,
    pub pal_id: u8,
    pub foe_tint: [f32; 4],
    pub orbit: OrbitState,
    pub terrain: Terrain,
    pub structures: StructureWorld,
    pub humans: Vec<Human>,
    pub vehicles: Vec<Vehicle>,
    pub helos: Vec<EnemyHelo>,
    pub guided: Vec<GuidedRound>,
    pub arcs: Vec<ArcRound>,
    pub sams: Vec<EnemySam>,
    pub weapon_states: Vec<WeaponState>,
    pub waves: WaveDirector,
    pub fx: FxWorld,
    pub director: Director,
    pub locker: LockerSave,
    pub rng: SeedRng,
    pub flash: f32,
    pub hit_fx: f32,
    pub static_fx: f32,
    pub score: u32,
    pub kills: u32,
    pub enemy_kia: u32,
    pub friendly_kia: u32,
    pub integrity: f32,
    pub flares: u16,
    pub last_banner: Option<String>,
    pub end_reason: Option<String>,
    pub world_dirty: bool,
    pub pacer: FramePacer,
}

impl SimWorld {
    pub fn new(fps_cap: FpsCap) -> Self {
        Self::create(0, 0, 1, GameModeKind::Siege, GameState::Brief, fps_cap)
    }

    /// Rebuild the full mission state for a chosen mode/map/airframe/difficulty.
    /// Mirrors the reset portion of `initGame` (`assets/index.html:16830-16980`)
    /// plus `setupSiege`.
    pub fn start_mission(
        &mut self,
        mode: GameModeKind,
        map_idx: usize,
        ac_idx: usize,
        diff_idx: usize,
    ) {
        let map_idx = map_idx.min(MAPS.len() - 1);
        let ac_idx = ac_idx.min(AIRCRAFT.len() - 1);
        let diff_idx = diff_idx.min(constants::DIFFS.len() - 1);
        let cap = self.pacer.cap;
        let locker = self.locker.clone();
        *self = Self::create(map_idx, ac_idx, diff_idx, mode, GameState::Play, cap);
        self.locker = locker;
        self.pacer.on_state_change(GameState::Play);
    }

    fn create(
        map_idx: usize,
        ac_idx: usize,
        diff_idx: usize,
        mode: GameModeKind,
        state: GameState,
        fps_cap: FpsCap,
    ) -> Self {
        let ac = &AIRCRAFT[ac_idx];
        let map_meta = MAPS[map_idx];
        let map_full = &MAPS_FULL[map_idx];
        let terrain = Terrain::new(map_meta);
        let lots = generate_lots(map_full);
        let mut structures = StructureWorld::new();
        structures.load_lots(map_full, &lots, &terrain);
        let rng = SeedRng::new(map_meta.seed);
        let mut humans = Vec::new();
        let [cx, cz] = map_full.layout.compound;
        // JACKAL: 12 pax (`SQUAD_N`). Siege/zombie dig in with 1.3x HP; story uses base HP.
        let hp_mult = if mode == GameModeKind::Story { 1.0 } else { 1.3 };
        for i in 0..SQUAD_N {
            let ox = ((i % 4) as f32 - 1.5) * 5.0 + ((i / 4) as f32 - 1.0) * 1.5;
            let oz = ((i / 4) as f32 - 1.0) * 4.0;
            let h = Human::spawn_soldier(
                i as u32 + 1, Team::Friendly, HumanRole::Rifle, "rifle",
                cx + ox, cz + 4.0 + oz, &terrain, diff_idx, 0,
            )
            .with_hp_mult(hp_mult);
            humans.push(h);
        }
        let weapons = loadout_for(ac);
        let weapon_states = weapons.iter().map(|w| WeaponState::new(w.mag)).collect();
        let mut waves = WaveDirector::new(mode);
        // Keep wave-spawned IDs clear of the friendly squad IDs.
        waves.next_id = 1000;
        Self {
            state,
            time: 0.0,
            time_scale: 1.0,
            map_idx,
            diff_idx,
            ac_idx,
            weapon_idx: 1.min(weapons.len() - 1),
            zoom_idx: 1,
            mode: SensorMode::WhiteHot,
            pal_id: 0,
            foe_tint: [0.0; 4],
            orbit: OrbitState::for_airframe(ac_idx),
            terrain,
            structures,
            humans,
            vehicles: Vec::new(),
            helos: Vec::new(),
            guided: Vec::new(),
            arcs: Vec::new(),
            sams: Vec::new(),
            weapon_states,
            waves,
            fx: FxWorld::default(),
            director: Director::default(),
            locker: LockerSave::default(),
            rng,
            flash: 0.0,
            hit_fx: 0.0,
            static_fx: 0.0,
            score: 0,
            kills: 0,
            enemy_kia: 0,
            friendly_kia: 0,
            integrity: 100.0,
            flares: ac.flares,
            last_banner: None,
            end_reason: None,
            world_dirty: true,
            pacer: FramePacer::new(fps_cap),
        }
    }

    /// Active player weapon through the selected airframe's 5-slot loadout.
    pub fn active_weapon(&self) -> &'static WeaponSpec {
        let ac = &AIRCRAFT[self.ac_idx.min(AIRCRAFT.len() - 1)];
        loadout_weapon(ac, self.weapon_idx)
    }

    pub fn transition(&mut self, next: GameState) {
        if self.state != next {
            self.state = next;
            self.pacer.on_state_change(next);
        }
    }

    pub fn slew_aim(&mut self, dx_px: f32, dy_px: f32, viewport_h_px: f32, sens: f32, cam: &CameraFrame) {
        if viewport_h_px <= 1.0 {
            return;
        }
        let wpp = (cam.dist * 2.0 * (cam.fov_rad * 0.5).tan() / viewport_h_px) * sens;
        let gfx = cam.fwd.x;
        let gfz = cam.fwd.z;
        let gl = (gfx * gfx + gfz * gfz).sqrt().max(1e-4);
        let fx = gfx / gl;
        let fz = gfz / gl;
        let k = 1.0 / cam.dep_rad.sin().max(0.3);
        self.orbit.aim_x += cam.right.x * dx_px * wpp - fx * dy_px * wpp * k;
        self.orbit.aim_z += cam.right.z * dx_px * wpp - fz * dy_px * wpp * k;
        let ar = (self.orbit.aim_x * self.orbit.aim_x + self.orbit.aim_z * self.orbit.aim_z).sqrt();
        if ar > AIM_MAX_RADIUS {
            let s = AIM_MAX_RADIUS / ar;
            self.orbit.aim_x *= s;
            self.orbit.aim_z *= s;
        }
    }

    /// Port of `tryFire` (`assets/index.html:19229-19357`) for the player gunship.
    /// Uses the airframe's 5-slot loadout rather than indexing `WEAPONS_CORE`; handles
    /// ammo/reload/heat/overheat, AA-seeker gating, spread, airburst, shell/rocket
    /// ballistic rounds, and missile/bomb guided rounds.
    pub fn try_fire(&mut self, cam: &CameraFrame) -> bool {
        let w = self.active_weapon();
        let slot = self.weapon_idx.min(self.weapon_states.len().saturating_sub(1));
        if slot >= self.weapon_states.len() {
            return false;
        }
        {
            let ws = &self.weapon_states[slot];
            if ws.cool > 0.0 || ws.reload > 0.0 || ws.overheat > 0.0 {
                return false;
            }
            if w.mag > 0 && ws.ammo == 0 {
                return false;
            }
        }

        let mut target = [
            self.orbit.aim_x,
            self.terrain.surf_h(self.orbit.aim_x, self.orbit.aim_z),
            self.orbit.aim_z,
        ];
        let mut aa_helo_id: Option<u32> = None;
        if w.aa_only {
            // `aaTarget()`: the seeker only accepts an enemy helo near the reticle.
            // (Raycast projection lands with the camera parity pass; this is the same
            // reticle-distance gate expressed in world metres at the aim point.)
            let mut best: Option<(u32, f32, f32, f32, f32, f32)> = None;
            let mut bd = 80.0_f32 * 80.0;
            for h in &self.helos {
                if !h.alive {
                    continue;
                }
                let d2 = (h.x - target[0]).powi(2) + (h.z - target[2]).powi(2);
                if d2 < bd {
                    bd = d2;
                    best = Some((h.id, h.x, h.y, h.z, h.vx, h.vz));
                }
            }
            let Some((id, hx, hy, hz, hvx, hvz)) = best else {
                return false;
            };
            aa_helo_id = Some(id);
            target = [hx + hvx * 0.25, hy + 2.0, hz + hvz * 0.25];
        }

        let cam_pos = [cam.pos.x, cam.pos.y, cam.pos.z];
        let dist = ((target[0] - cam_pos[0]).powi(2)
            + (target[1] - cam_pos[1]).powi(2)
            + (target[2] - cam_pos[2]).powi(2))
        .sqrt()
        .max(1.0);
        let heat_mul = if w.mag == 0 {
            1.0 + self.weapon_states[slot].heat * 1.5
        } else {
            1.0
        };
        let sp = w.spread * heat_mul;
        if sp > 0.0 {
            for c in &mut target {
                *c += self.rng.range(-sp, sp) * dist;
            }
        }
        if w.airburst > 0.0 && w.kind == WeaponKind::Shell {
            target[1] += w.airburst;
        }

        {
            let ws = &mut self.weapon_states[slot];
            ws.cool = 1.0 / w.rate.max(0.1);
            if w.mag > 0 {
                ws.ammo = ws.ammo.saturating_sub(1);
                if ws.ammo == 0 {
                    ws.reload = w.reload;
                }
            } else {
                ws.heat = (ws.heat + w.heat_per).min(1.0);
                if ws.heat >= 1.0 {
                    ws.overheat = 2.6;
                }
            }
        }

        let side = if AIRCRAFT[self.ac_idx.min(AIRCRAFT.len() - 1)].key == "ah64" { 0.0 } else { 4.0 };
        let muzzle = [cam_pos[0], cam_pos[1] - side, cam_pos[2]];
        let mut collapses: Vec<CollapseEvent> = Vec::new();
        match w.kind {
            WeaponKind::Missile | WeaponKind::Bomb => {
                self.guided.push(GuidedRound::from_spec(
                    w,
                    [muzzle[0], muzzle[1] - 3.0, muzzle[2]],
                    target,
                    aa_helo_id,
                ));
                self.director.say("FCO", "Weapon released. Lasing target.", 2.5);
            }
            WeaponKind::Shell | WeaponKind::Rocket => {
                // Ballistic `G.shells` round: tracer now, detonation on arrival.
                let tracer_col = if w.kind == WeaponKind::Rocket {
                    [1.0, 0.65, 0.32]
                } else {
                    [1.0, 0.85, 0.55]
                };
                self.fx.spawn_tracer(muzzle, target, w.speed, tracer_col);
                self.arcs.push(ArcRound::from_weapon(w, muzzle, target, 0.0));
            }
            _ => {
                // Beam/arc/strike special weapons are wired through their own
                // processors in Phase 1D; keep a working detonation until then.
                self.fx.spawn_tracer(muzzle, target, w.speed, [0.7, 0.85, 1.0]);
                let det = apply_detonation(
                    target[0], target[1], target[2],
                    w.blast_r, w.dmg, w.vdmg, w.bdmg, w.shake, w.flash,
                    &mut self.terrain, &mut self.structures, &mut self.humans,
                    &mut self.vehicles, &mut self.helos, &mut collapses,
                );
                self.on_detonation(det);
            }
        }

        // Recoil/kick from `tryFire` (`W.r > 15 ? 1.1 : W.r > 7 ? .35 : .08`).
        let kick = match w.kind {
            WeaponKind::Bomb => 0.2,
            WeaponKind::Missile => 0.4,
            _ => {
                if w.blast_r > 15.0 {
                    1.1
                } else if w.blast_r > 7.0 {
                    0.35
                } else {
                    0.08
                }
            }
        };
        self.orbit.shake = (self.orbit.shake + kick).min(14.0);
        self.orbit.recoil = (self.orbit.recoil + kick * 0.8).min(4.0);
        true
    }

    fn on_detonation(&mut self, det: combat::DetonationEvent) {
        self.fx.spawn_explosion(det.x, det.y, det.z, det.radius, &mut self.rng);
        self.score += det.score_gain;
        self.kills += det.kills;
        self.enemy_kia += det.kills;
        self.director.register_kill(det.kills + det.v_kills, det.score_gain);
        self.orbit.shake = (self.orbit.shake + det.shake).min(14.0);
        self.orbit.recoil = (self.orbit.recoil + det.shake * 0.5).min(4.0);
        self.flash = self.flash.max(det.flash);
        if det.kills > 0 || det.v_kills > 0 {
            self.hit_fx = 1.0;
        }
    }

    /// `updateWaves` clear block (index.html:17403-17420): full rack rearm, flares
    /// refilled, integrity +10 capped at 100.
    fn rearm_after_wave(&mut self) {
        let ac = &AIRCRAFT[self.ac_idx.min(AIRCRAFT.len() - 1)];
        let load = loadout_for(ac);
        for (ws, w) in self.weapon_states.iter_mut().zip(load.iter()) {
            ws.reload = 0.0;
            ws.ammo = w.mag;
            ws.heat = 0.0;
            ws.overheat = 0.0;
        }
        self.flares = ac.flares;
        self.integrity = (self.integrity + 10.0).min(100.0);
    }

    /// `checkLoss` (`assets/index.html:18390-18408`): compound lost at 10 friendly
    /// KIA in siege/zombie (8 in story), or all hands down; also aircraft shoot-down.
    fn check_loss(&mut self) {
        if self.state != GameState::Play {
            return;
        }
        let standing = self.humans.iter().filter(|h| h.team == Team::Friendly && h.alive).count();
        let bodies = self.humans.iter().filter(|h| h.team == Team::Friendly && !h.alive).count() as u32;
        let lost = self.friendly_kia.max(bodies);
        let siege = matches!(self.waves.mode, GameModeKind::Siege | GameModeKind::Zombie);
        let zombie = self.waves.mode == GameModeKind::Zombie;
        let wv = self.waves.wave_n.max(1);
        let ac = &AIRCRAFT[self.ac_idx.min(AIRCRAFT.len() - 1)];
        let reason = if self.integrity <= 0.0 {
            Some(format!("{} 21 SHOT DOWN", ac.call))
        } else if lost >= if siege { 10 } else { 8 } {
            Some(if zombie {
                format!("THE HORDE OVERRAN JACKAL ON WAVE {wv}")
            } else if siege {
                format!("COMPOUND OVERRUN ON WAVE {wv}")
            } else {
                "JACKAL COMBAT INEFFECTIVE".to_string()
            })
        } else if standing == 0 && lost > 0 {
            Some(if zombie {
                format!("THE HORDE OVERRAN JACKAL ON WAVE {wv}")
            } else if siege {
                format!("JACKAL WIPED OUT ON WAVE {wv}")
            } else {
                "JACKAL COMBAT INEFFECTIVE".to_string()
            })
        } else {
            None
        };
        if let Some(r) = reason {
            self.end_reason = Some(r);
            self.transition(GameState::End);
        }
    }

    pub fn step(&mut self, dt: f32, input: &InputState, aspect: f32) -> CameraFrame {
        let dt = dt * self.time_scale;
        if self.state != GameState::Pause {
            self.time += dt;
            self.update_orbit(dt);

            // Tick the airframe's five slots (`updateWeapons`, index.html:19494).
            let ac = &AIRCRAFT[self.ac_idx.min(AIRCRAFT.len() - 1)];
            let load = loadout_for(ac);
            for (ws, w) in self.weapon_states.iter_mut().zip(load.iter()) {
                ws.cool = (ws.cool - dt).max(0.0);
                if ws.reload > 0.0 {
                    ws.reload -= dt;
                    if ws.reload <= 0.0 {
                        ws.reload = 0.0;
                        ws.ammo = w.mag;
                    }
                }
                if ws.overheat > 0.0 {
                    ws.overheat -= dt;
                    if ws.overheat <= 0.0 {
                        ws.overheat = 0.0;
                        ws.heat = 0.35;
                    }
                } else if !(input.firing && w.mag == 0) {
                    ws.heat = (ws.heat - dt * 0.32).max(0.0);
                }
            }

            let map_full = &MAPS_FULL[self.map_idx.min(MAPS_FULL.len() - 1)];
            let [obj_x, obj_z] = map_full.layout.compound;
            let cam_pos = [
                self.orbit.cx + self.orbit.angle.cos() * self.orbit.radius,
                self.orbit.alt,
                self.orbit.cz + self.orbit.angle.sin() * self.orbit.radius,
            ];
            self.structures.step(dt);

            let (inf_events, inf_out) = step_humans(
                &mut self.humans, dt, self.diff_idx, obj_x, obj_z, cam_pos,
                &self.terrain, &mut self.rng,
            );
            self.friendly_kia += inf_out.friendly_kia;
            self.enemy_kia += inf_out.enemy_kia;
            for ev in inf_events {
                match ev {
                    InfantryEvent::Fire(f) => {
                        if f.visible {
                            let speed = if f.heavy { 700.0 } else { 850.0 };
                            self.fx.spawn_tracer(f.from, f.to, speed, f.color);
                        }
                    }
                    InfantryEvent::SamLaunch { x, y, z } => {
                        let camdist = ((cam_pos[0] - x).powi(2) + (cam_pos[2] - z).powi(2)).sqrt();
                        self.sams.push(EnemySam {
                            x, y, z,
                            vx: 0.0, vy: 60.0, vz: 0.0,
                            t: 0.0,
                            dur: (camdist / 380.0).clamp(3.2, 7.0),
                            decoy: None,
                        });
                    }
                }
            }

            step_vehicles(&mut self.vehicles, dt, obj_x, obj_z, &self.terrain);
            for h in &mut self.helos {
                h.step(dt, obj_x, obj_z, &self.terrain);
            }

            let mut collapses: Vec<CollapseEvent> = Vec::new();
            let laser = Some([
                self.orbit.aim_x,
                self.terrain.surf_h(self.orbit.aim_x, self.orbit.aim_z),
                self.orbit.aim_z,
            ]);
            let dets = step_guided(
                &mut self.guided, dt, laser,
                &mut self.terrain, &mut self.structures, &mut self.humans,
                &mut self.vehicles, &mut self.helos, &mut collapses,
            );
            for det in dets {
                self.on_detonation(det);
            }
            let arc_dets = step_arcs(
                &mut self.arcs, dt,
                &mut self.terrain, &mut self.structures, &mut self.humans,
                &mut self.vehicles, &mut self.helos, &mut collapses,
            );
            for det in arc_dets {
                self.on_detonation(det);
            }
            self.fx.step(dt);
            self.director.step(dt);

            let sam_hits = step_sams(&mut self.sams, dt, cam_pos);
            if sam_hits > 0 && self.state == GameState::Play {
                let ac = &AIRCRAFT[self.ac_idx.min(AIRCRAFT.len() - 1)];
                self.integrity = (self.integrity - ac.sam_dmg * sam_hits as f32).max(0.0);
                self.hit_fx = 1.0;
                self.static_fx = 1.0;
                if self.integrity <= 0.0 {
                    self.end_reason = Some(format!("{} 21 SHOT DOWN", ac.call));
                    self.transition(GameState::End);
                }
            }

            if self.state == GameState::Play {
                if let Some(ev) = self.waves.step(
                    dt, self.diff_idx, obj_x, obj_z, &self.terrain, &mut self.rng,
                    &mut self.humans, &mut self.vehicles, &mut self.helos,
                ) {
                    self.score += ev.bonus_score;
                    self.last_banner = Some(ev.banner.clone());
                    if ev.rearm {
                        self.rearm_after_wave();
                    }
                    if ev.victory {
                        self.end_reason = Some(ev.banner);
                        self.transition(GameState::End);
                    }
                }
                self.check_loss();
            }

            self.flash = (self.flash - dt * 2.5).max(0.0);
            self.hit_fx = (self.hit_fx - dt * 3.0).max(0.0);
            self.static_fx = (self.static_fx - dt * 2.0).max(0.0);
        }
        let cam = self.compute_camera(aspect);
        if self.state == GameState::Play {
            if input.slew_dx_px != 0.0 || input.slew_dy_px != 0.0 {
                self.slew_aim(
                    input.slew_dx_px,
                    input.slew_dy_px,
                    input.viewport_h_px,
                    input.sensitivity.max(0.1),
                    &cam,
                );
            }
            if input.firing {
                self.try_fire(&cam);
            }
        }
        cam
    }

    fn update_orbit(&mut self, dt: f32) {
        let ac = &AIRCRAFT[self.ac_idx.min(AIRCRAFT.len() - 1)];
        let target_fov = zoom_fov_deg(self.active_weapon().fov, self.zoom_idx).to_radians();
        let o = &mut self.orbit;
        let dc = ((o.tcx - o.cx).powi(2) + (o.tcz - o.cz).powi(2)).sqrt();
        if dc > 0.5 {
            let k = dc.min(ORBIT_SLEW_SPEED * dt) / dc;
            o.cx += (o.tcx - o.cx) * k;
            o.cz += (o.tcz - o.cz) * k;
        }
        o.alt = o.alt.clamp(ac.alt_min, ac.alt_max);
        o.radius = o.radius.clamp(ac.orbit_r * ORBIT_R_MIN_MULT, ac.orbit_r * ORBIT_R_MAX_MULT);
        o.angle += (dt * ac.speed) / o.radius;
        o.shake = (o.shake - dt * 2.8).max(0.0);
        o.recoil = (o.recoil - dt * 6.0).max(0.0);

        o.fov_rad += (target_fov - o.fov_rad) * (dt * 8.0).min(1.0);
    }

    pub fn compute_camera(&self, aspect: f32) -> CameraFrame {
        let ac = &AIRCRAFT[self.ac_idx.min(AIRCRAFT.len() - 1)];
        let o = &self.orbit;
        let bob = if ac.key == "ah64" { 3.0 } else { 6.0 };
        let pos = Vec3::new(
            o.cx + o.angle.cos() * o.radius,
            o.alt + (self.time * 0.21).sin() * bob,
            o.cz + o.angle.sin() * o.radius,
        );
        let ay = self.terrain.ground_h(o.aim_x, o.aim_z);
        let dist_est = (Vec3::new(o.aim_x, ay, o.aim_z) - pos).length().max(1.0);
        let vs = dist_est * (o.fov_rad * 0.5).tan();
        let sh = o.shake * vs * 0.012;
        let jitter = vs * if ac.key == "ah64" { 0.0035 } else { 0.0012 };
        let target = Vec3::new(
            o.aim_x + (self.time * 37.0).sin() * sh + (self.time * 1.7).sin() * jitter,
            ay + (self.time * 41.0).cos() * sh + o.recoil * vs * 0.03,
            o.aim_z + (self.time * 29.0 + 1.0).sin() * sh + (self.time * 1.3).cos() * jitter,
        );
        let delta = target - pos;
        let dist = delta.length().max(1.0);
        let fwd = delta / dist;
        let right = Vec3::new(-fwd.z, 0.0, fwd.x).normalize_or_zero();
        let up = right.cross(fwd);
        let dep_rad = (-fwd.y).clamp(-1.0, 1.0).asin();
        let near = (dist * 0.25).max(15.0);
        let far = dist + 7000.0;
        let view = Mat4::look_at_rh(pos, target, Vec3::Y);
        let proj = Mat4::perspective_rh_gl(o.fov_rad, aspect.max(0.5), near, far);
        let vp = proj * view;
        CameraFrame { pos, target, fwd, right, up, dist, fov_rad: o.fov_rad, dep_rad, view, proj, vp }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_pacer_skips_when_paused_except_dirty() {
        let mut pacer = FramePacer::new(FpsCap::Fps60);
        pacer.on_state_change(GameState::Pause);
        assert!(pacer.begin_frame(GameState::Pause, 0.016).0);
        assert!(!pacer.begin_frame(GameState::Pause, 0.016).0);
        pacer.on_resize();
        assert!(pacer.begin_frame(GameState::Pause, 0.016).0);
        assert!(!pacer.begin_frame(GameState::Pause, 0.016).0);
    }

    #[test]
    fn frame_pacer_caps_brief_at_15fps() {
        let mut pacer = FramePacer::new(FpsCap::Unlimited);
        assert!(!pacer.begin_frame(GameState::Brief, 0.016).0);
        assert!(pacer.begin_frame(GameState::Brief, 0.055).0);
    }

    #[test]
    fn fixed_dt_keeps_30fps_accurate() {
        let mut pacer = FramePacer::new(FpsCap::Fps30);
        assert_eq!(pacer.advance_sim(1.0 / 30.0), 2);
    }

    #[test]
    fn mission_create_uses_airframe_loadout_and_full_squad() {
        let mut sim = SimWorld::new(FpsCap::Fps60);
        sim.start_mission(GameModeKind::Siege, 0, 2, 1);
        assert_eq!(sim.state, GameState::Play);
        assert_eq!(sim.waves.mode, GameModeKind::Siege);
        assert_eq!(sim.humans.iter().filter(|h| h.team == Team::Friendly && h.alive).count(), SQUAD_N);
        let ac = &AIRCRAFT[2];
        assert_eq!(sim.weapon_idx, 1);
        assert_eq!(sim.active_weapon().key, ac.weapons[1]);
        assert_eq!(sim.active_weapon().key, "hydra");
        assert_eq!(sim.weapon_states.len(), 5);
    }

    #[test]
    fn try_fire_decrements_active_slot_ammo_and_spawns_round() {
        let mut sim = SimWorld::new(FpsCap::Fps60);
        sim.start_mission(GameModeKind::Siege, 0, 0, 1);
        sim.weapon_idx = 1; // Bofors on AC-130U, mag 4
        let cam = sim.compute_camera(1.6);
        let before = sim.weapon_states[1].ammo;
        assert!(sim.try_fire(&cam));
        assert_eq!(sim.weapon_states[1].ammo, before - 1);
        assert_eq!(sim.arcs.len(), 1);
        assert!(sim.try_fire(&cam) == false, "cooldown blocks immediate refire");

        // Belt-fed slot 0 uses heat rather than a magazine.
        sim.weapon_idx = 0;
        let cam = sim.compute_camera(1.6);
        assert!(sim.try_fire(&cam));
        assert!(sim.weapon_states[0].heat > 0.0);
        assert_eq!(sim.weapon_states[0].ammo, 0);
    }

    #[test]
    fn stinger_requires_an_aa_target() {
        let mut sim = SimWorld::new(FpsCap::Fps60);
        sim.start_mission(GameModeKind::Siege, 0, 2, 1); // AH-64E
        sim.weapon_idx = 4; // stinger
        let ax = sim.orbit.aim_x;
        let az = sim.orbit.aim_z;
        let mut cam = sim.compute_camera(1.6);
        assert!(!sim.try_fire(&cam), "no helo in reticle");

        let terrain = &sim.terrain;
        let mut helo = EnemyHelo::spawn_hind(999, ax, az, terrain, 1);
        helo.x = ax;
        helo.z = az;
        sim.helos.push(helo);
        cam = sim.compute_camera(1.6);
        assert!(sim.try_fire(&cam), "stinger locks onto helo near reticle");
        assert_eq!(sim.guided.len(), 1);
        assert_eq!(sim.guided[0].aa_helo_id, Some(999));
    }

    #[test]
    fn wave_clear_rearms_rack_flares_and_restores_integrity() {
        let mut sim = SimWorld::new(FpsCap::Fps60);
        sim.start_mission(GameModeKind::Siege, 0, 0, 1);
        sim.weapon_states[1].ammo = 0;
        sim.weapon_states[1].reload = 2.0;
        sim.flares = 0;
        sim.integrity = 40.0;
        sim.rearm_after_wave();
        assert_eq!(sim.weapon_states[1].ammo, 4);
        assert_eq!(sim.weapon_states[1].reload, 0.0);
        assert_eq!(sim.flares, AIRCRAFT[0].flares);
        assert_eq!(sim.integrity, 50.0);
    }
}
