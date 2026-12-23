//! Lightweight particle, tracer streak, shockwave ring, and flash-light pool.
//! Capped budgets keep frame times smooth on mobile ARM64 GPUs.

use crate::terrain::SeedRng;

pub const MAX_PARTICLES: usize = 320;
pub const MAX_TRACERS: usize = 48;
pub const MAX_RINGS: usize = 12;

#[derive(Debug, Clone)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub size: f32,
    pub grow: f32,
    pub age: f32,
    pub life: f32,
    pub heat: f32,
    pub heat_decay: f32,
    pub color: [f32; 3],
    pub drag: f32,
    pub buoy: f32,
}

#[derive(Debug, Clone)]
pub struct TracerStreak {
    pub x0: f32,
    pub y0: f32,
    pub z0: f32,
    pub dx: f32,
    pub dy: f32,
    pub dz: f32,
    pub dist: f32,
    pub traveled: f32,
    pub speed: f32,
    pub len: f32,
    pub color: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct ShockRing {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub radius: f32,
    pub max_radius: f32,
    pub age: f32,
    pub life: f32,
}

#[derive(Debug, Default, Clone)]
pub struct FxWorld {
    pub particles: Vec<Particle>,
    pub tracers: Vec<TracerStreak>,
    pub rings: Vec<ShockRing>,
}

impl FxWorld {
    pub fn clear(&mut self) {
        self.particles.clear();
        self.tracers.clear();
        self.rings.clear();
    }

    pub fn spawn_explosion(&mut self, x: f32, y: f32, z: f32, radius: f32, rng: &mut SeedRng) {
        let count = ((radius * 0.7).round() as usize).clamp(6, 26);
        for _ in 0..count {
            if self.particles.len() >= MAX_PARTICLES {
                self.particles.remove(0);
            }
            let ang = rng.range(0.0, std::f32::consts::TAU);
            let spd = rng.range(3.0, radius * 0.9);
            let is_fire = rng.next_f32() < 0.45;
            self.particles.push(Particle {
                x: x + rng.range(-radius * 0.15, radius * 0.15),
                y: y + rng.range(0.4, 2.0),
                z: z + rng.range(-radius * 0.15, radius * 0.15),
                vx: ang.cos() * spd,
                vy: rng.range(2.0, radius * 0.65),
                vz: ang.sin() * spd,
                size: rng.range(1.2, (radius * 0.25).max(1.8)),
                grow: rng.range(2.0, 5.0),
                age: 0.0,
                life: if is_fire { rng.range(0.4, 1.1) } else { rng.range(2.2, 5.0) },
                heat: if is_fire { 1.4 } else { 0.68 },
                heat_decay: if is_fire { 0.9 } else { 0.16 },
                color: if is_fire { [1.0, 0.72, 0.30] } else { [0.58, 0.54, 0.48] },
                drag: if is_fire { 1.6 } else { 0.9 },
                buoy: if is_fire { 6.0 } else { 3.2 },
            });
        }
        if self.rings.len() >= MAX_RINGS {
            self.rings.remove(0);
        }
        self.rings.push(ShockRing {
            x,
            y: y + 0.5,
            z,
            radius: 1.0,
            max_radius: (radius * 1.4).max(6.0),
            age: 0.0,
            life: (radius * 0.04).clamp(0.35, 1.2),
        });
    }

    pub fn spawn_tracer(&mut self, from: [f32; 3], to: [f32; 3], speed: f32, color: [f32; 3]) {
        if self.tracers.len() >= MAX_TRACERS {
            self.tracers.remove(0);
        }
        let dx = to[0] - from[0];
        let dy = to[1] - from[1];
        let dz = to[2] - from[2];
        let dist = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0);
        self.tracers.push(TracerStreak {
            x0: from[0],
            y0: from[1],
            z0: from[2],
            dx: dx / dist,
            dy: dy / dist,
            dz: dz / dist,
            dist,
            traveled: 0.0,
            speed: speed.max(200.0),
            len: (dist * 0.08).clamp(14.0, 48.0),
            color,
        });
    }

    pub fn step(&mut self, dt: f32) {
        let mut i = self.particles.len();
        while i > 0 {
            i -= 1;
            let dead = {
                let p = &mut self.particles[i];
                p.age += dt;
                let drag_k = (1.0 - p.drag * dt).max(0.0);
                p.vx *= drag_k;
                p.vy = p.vy * drag_k + p.buoy * dt;
                p.vz *= drag_k;
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                p.z += p.vz * dt;
                p.size += p.grow * dt;
                p.heat = (p.heat - p.heat_decay * dt).max(0.32);
                p.age >= p.life
            };
            if dead {
                self.particles.swap_remove(i);
            }
        }

        let mut j = self.tracers.len();
        while j > 0 {
            j -= 1;
            let done = {
                let t = &mut self.tracers[j];
                t.traveled += t.speed * dt;
                t.traveled >= t.dist + t.len
            };
            if done {
                self.tracers.swap_remove(j);
            }
        }

        let mut k = self.rings.len();
        while k > 0 {
            k -= 1;
            let done = {
                let r = &mut self.rings[k];
                r.age += dt;
                let u = (r.age / r.life).clamp(0.0, 1.0);
                r.radius = 1.0 + (r.max_radius - 1.0) * (1.0 - (1.0 - u) * (1.0 - u));
                r.age >= r.life
            };
            if done {
                self.rings.swap_remove(k);
            }
        }
    }
}
