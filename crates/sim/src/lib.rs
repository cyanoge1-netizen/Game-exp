//! Platform-agnostic simulation core for Spectre Overwatch.
//! Zero GPU or Android dependencies so `cargo test -p spectre-sim` runs on Linux.

pub mod constants;
pub mod leaderboard;
pub mod terrain;
pub mod weapons;

use std::time::Duration;

use constants::{
    zoom_fov_deg, AIRCRAFT, AIM_MAX_RADIUS, DEMO_FPS_CAP, FIXED_DT_CAP_SECS, MAPS,
    ORBIT_R_MAX_MULT, ORBIT_R_MIN_MULT, ORBIT_SLEW_SPEED, SIM_FIXED_DT_SECS, WEAPONS_CORE,
};
use glam::{Mat4, Vec3};
use serde::{Deserialize, Serialize};
use terrain::Terrain;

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
    pub ac_idx: usize,
    pub weapon_idx: usize,
    pub zoom_idx: usize,
    pub mode: SensorMode,
    pub pal_id: u8,
    pub foe_tint: [f32; 4],
    pub orbit: OrbitState,
    pub terrain: Terrain,
    pub flash: f32,
    pub hit_fx: f32,
    pub static_fx: f32,
    pub score: u32,
    pub integrity: f32,
    pub flares: u16,
    pub pacer: FramePacer,
}

impl SimWorld {
    pub fn new(fps_cap: FpsCap) -> Self {
        let ac = &AIRCRAFT[0];
        Self {
            state: GameState::Brief,
            time: 0.0,
            time_scale: 1.0,
            ac_idx: 0,
            weapon_idx: 1,
            zoom_idx: 0,
            mode: SensorMode::WhiteHot,
            pal_id: 0,
            foe_tint: [0.0; 4],
            orbit: OrbitState::for_airframe(0),
            terrain: Terrain::new(MAPS[0]),
            flash: 0.0,
            hit_fx: 0.0,
            static_fx: 0.0,
            score: 0,
            integrity: 100.0,
            flares: ac.flares,
            pacer: FramePacer::new(fps_cap),
        }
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

    pub fn step(&mut self, dt: f32, input: &InputState, aspect: f32) -> CameraFrame {
        let dt = dt * self.time_scale;
        if self.state != GameState::Pause {
            self.time += dt;
            self.update_orbit(dt);
            // TODO(port): index.html:16271 updateStructures(dt)
            // TODO(port): index.html:18222 updateDirector(dt) / 17366 updateWaves(dt)
            // TODO(port): index.html:19494 updateWeapons(dt) / 19399 updateGuided(dt)
            // TODO(port): index.html:15266 updateProjectiles(dt) / 20051 updateBlasts(dt)
            // TODO(port): index.html:12608 Human / 13923 Vehicle / 12171 EnemyHelo
            // TODO(port): index.html:18737 updateRWR(dt)
            self.flash = (self.flash - dt * 2.5).max(0.0);
            self.hit_fx = (self.hit_fx - dt * 3.0).max(0.0);
            self.static_fx = (self.static_fx - dt * 2.0).max(0.0);
        }
        let cam = self.compute_camera(aspect);
        if self.state == GameState::Play && (input.slew_dx_px != 0.0 || input.slew_dy_px != 0.0) {
            self.slew_aim(
                input.slew_dx_px,
                input.slew_dy_px,
                input.viewport_h_px,
                input.sensitivity.max(0.1),
                &cam,
            );
        }
        cam
    }

    fn update_orbit(&mut self, dt: f32) {
        let ac = &AIRCRAFT[self.ac_idx.min(AIRCRAFT.len() - 1)];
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

        let w = &WEAPONS_CORE[self.weapon_idx.min(WEAPONS_CORE.len() - 1)];
        let target_fov = zoom_fov_deg(w.fov, self.zoom_idx).to_radians();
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
}
