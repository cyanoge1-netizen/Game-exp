//! 1:1 port of Siege and Zombie wave director (`assets/index.html:17359-17525`).

use crate::entities::{EnemyHelo, Human, HumanRole, Team, Vehicle, VehicleKind};
use crate::terrain::{SeedRng, Terrain};

pub const WAVES_TO_WIN: u16 = 12;
pub const ZOMBIE_BOX_EVERY: u16 = 2;
pub const ZOMBIE_ALIVE_CAP: usize = 260;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameModeKind {
    Story,
    Siege,
    Zombie,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WavePhase {
    Prep,
    Fight,
}

#[derive(Debug, Clone)]
pub struct WaveEvent {
    pub banner: String,
    pub bonus_score: u32,
    pub wave_cleared: Option<u16>,
    pub victory: bool,
}

#[derive(Debug, Clone)]
pub struct WaveDirector {
    pub mode: GameModeKind,
    pub wave_n: u16,
    pub phase: WavePhase,
    pub t: f32,
    pub prep: f32,
    pub clear_t: f32,
    pub to_spawn: usize,
    pub spawn_cd: f32,
    pub remaining: usize,
    pub next_id: u32,
}

impl WaveDirector {
    pub fn new(mode: GameModeKind) -> Self {
        Self {
            mode,
            wave_n: 0,
            phase: WavePhase::Prep,
            t: 0.0,
            prep: 3.0,
            clear_t: 0.0,
            to_spawn: 0,
            spawn_cd: 0.0,
            remaining: 0,
            next_id: 1,
        }
    }

    pub fn zombie_mix(wave: u16) -> (f32, f32) {
        let n = wave as f32;
        let runner = if wave < 3 { 0.0 } else { (0.07 * (n - 2.0)).min(0.4) };
        let brute = if wave < 6 { 0.0 } else { (0.012 * (n - 4.0)).min(0.08) };
        (runner, brute)
    }

    pub fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        id
    }

    pub fn step(
        &mut self,
        dt: f32,
        diff: usize,
        obj_x: f32,
        obj_z: f32,
        terrain: &Terrain,
        rng: &mut SeedRng,
        humans: &mut Vec<Human>,
        vehicles: &mut Vec<Vehicle>,
        helos: &mut Vec<EnemyHelo>,
    ) -> Option<WaveEvent> {
        self.t += dt;
        match self.phase {
            WavePhase::Prep => {
                if self.t >= self.prep {
                    let next = self.wave_n + 1;
                    self.start_wave(next, diff, obj_x, obj_z, terrain, rng, humans, vehicles, helos);
                    return Some(WaveEvent {
                        banner: format!("WAVE {next}"),
                        bonus_score: 0,
                        wave_cleared: None,
                        victory: false,
                    });
                }
                None
            }
            WavePhase::Fight => {
                if self.mode == GameModeKind::Zombie {
                    self.spawn_zombie_step(dt, obj_x, obj_z, terrain, rng, humans);
                }
                let alive_enemies = humans.iter().filter(|h| h.alive && h.team == Team::Enemy).count()
                    + vehicles.iter().filter(|v| v.alive && v.team == Team::Enemy).count()
                    + helos.iter().filter(|h| h.alive).count();
                self.remaining = alive_enemies + self.to_spawn;

                if self.mode != GameModeKind::Zombie && self.remaining > 0 {
                    let late = if self.wave_n <= 4 { 78.0 } else { 115.0 };
                    let thin = if self.wave_n <= 4 { 38.0 } else { 55.0 };
                    if self.t > late || (self.t > thin && self.remaining <= 3) {
                        self.clear_t += dt;
                        if self.clear_t > 8.0 {
                            self.remaining = 0;
                        }
                    } else {
                        self.clear_t = 0.0;
                    }
                }

                if self.remaining == 0 {
                    let cleared = self.wave_n;
                    if self.mode == GameModeKind::Siege && cleared >= WAVES_TO_WIN {
                        return Some(WaveEvent {
                            banner: format!("{WAVES_TO_WIN} WAVES REPELLED"),
                            bonus_score: 500 * cleared as u32,
                            wave_cleared: Some(cleared),
                            victory: true,
                        });
                    }
                    let bonus = 500 * cleared as u32;
                    self.phase = WavePhase::Prep;
                    self.t = 0.0;
                    self.prep = if self.mode == GameModeKind::Zombie {
                        9.0
                    } else if cleared >= 8 {
                        5.0
                    } else if cleared <= 3 {
                        6.0
                    } else {
                        8.0
                    };
                    return Some(WaveEvent {
                        banner: format!("WAVE {cleared} CLEAR"),
                        bonus_score: bonus,
                        wave_cleared: Some(cleared),
                        victory: false,
                    });
                }
                None
            }
        }
    }

    fn start_wave(
        &mut self,
        n: u16,
        diff: usize,
        obj_x: f32,
        obj_z: f32,
        terrain: &Terrain,
        rng: &mut SeedRng,
        humans: &mut Vec<Human>,
        vehicles: &mut Vec<Vehicle>,
        helos: &mut Vec<EnemyHelo>,
    ) {
        self.wave_n = n;
        self.phase = WavePhase::Fight;
        self.t = 0.0;
        self.clear_t = 0.0;

        if self.mode == GameModeKind::Zombie {
            self.to_spawn = 14 + n as usize * 8;
            self.spawn_cd = 0.1;
            return;
        }

        let groups = (2 + (n as f32 * 0.9).round() as usize).min(12);
        let per = (3.5 + n as f32 * 0.45).min(8.5).round() as usize;
        for _ in 0..groups {
            let ang = rng.range(0.0, std::f32::consts::TAU);
            let dist = rng.range(160.0, 330.0);
            let gx = obj_x + ang.cos() * dist;
            let gz = obj_z + ang.sin() * dist;
            for _ in 0..per {
                let id = self.alloc_id();
                let sx = gx + rng.range(-12.0, 12.0);
                let sz = gz + rng.range(-12.0, 12.0);
                let role = if rng.next_f32() < 0.14 { HumanRole::Rpg } else { HumanRole::Rifle };
                humans.push(Human::spawn_soldier(id, Team::Enemy, role, sx, sz, terrain, diff, n));
            }
        }

        if n >= 5 {
            let count = (1 + ((n - 4) as f32 * 0.9) as usize).min(7);
            for _ in 0..count {
                let ang = rng.range(0.0, std::f32::consts::TAU);
                let dist = rng.range(240.0, 380.0);
                let vx = obj_x + ang.cos() * dist;
                let vz = obj_z + ang.sin() * dist;
                let kind = if n < 7 {
                    VehicleKind::Technical
                } else if n < 10 {
                    if rng.next_f32() < 0.5 { VehicleKind::Apc } else { VehicleKind::Howitzer }
                } else {
                    if rng.next_f32() < 0.45 { VehicleKind::Tank } else { VehicleKind::Bmp }
                };
                let id = self.alloc_id();
                vehicles.push(Vehicle::spawn(id, Team::Enemy, kind, vx, vz, terrain, n));
            }
        }

        if n >= 7 && n % 2 == 1 {
            let id = self.alloc_id();
            helos.push(EnemyHelo::spawn_hind(id, obj_x, obj_z, terrain, n));
        }

        let sams = if n >= 6 { ((n - 2) / 4).min(3) } else { 0 };
        for _ in 0..sams {
            let ang = rng.range(0.0, std::f32::consts::TAU);
            let dist = rng.range(160.0, 300.0);
            let id = self.alloc_id();
            humans.push(Human::spawn_soldier(
                id,
                Team::Enemy,
                HumanRole::Sam,
                obj_x + ang.cos() * dist,
                obj_z + ang.sin() * dist,
                terrain,
                diff,
                n,
            ));
        }
    }

    fn spawn_zombie_step(
        &mut self,
        dt: f32,
        obj_x: f32,
        obj_z: f32,
        terrain: &Terrain,
        rng: &mut SeedRng,
        humans: &mut Vec<Human>,
    ) {
        if self.to_spawn == 0 {
            return;
        }
        self.spawn_cd -= dt;
        let alive_z = humans.iter().filter(|h| h.alive && h.is_zombie()).count();
        if self.spawn_cd > 0.0 || alive_z >= ZOMBIE_ALIVE_CAP {
            return;
        }
        let batch = self.to_spawn.min(4).min(ZOMBIE_ALIVE_CAP - alive_z);
        let (runner_p, brute_p) = Self::zombie_mix(self.wave_n);
        for _ in 0..batch {
            let r = rng.next_f32();
            let role = if r < brute_p {
                HumanRole::ZombieBrute
            } else if r < brute_p + runner_p {
                HumanRole::ZombieRunner
            } else {
                HumanRole::ZombieWalker
            };
            let ang = rng.range(0.0, std::f32::consts::TAU);
            let dist = rng.range(140.0, 300.0);
            let id = self.alloc_id();
            humans.push(Human::spawn_zombie(
                id,
                role,
                self.wave_n,
                obj_x + ang.cos() * dist,
                obj_z + ang.sin() * dist,
                terrain,
                rng,
            ));
            self.to_spawn -= 1;
        }
        self.spawn_cd = 0.65;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::MAPS;

    #[test]
    fn zombie_mix_matches_index_html() {
        assert_eq!(WaveDirector::zombie_mix(1), (0.0, 0.0));
        let (r3, b3) = WaveDirector::zombie_mix(3);
        assert!((r3 - 0.07).abs() < 1e-5);
        assert_eq!(b3, 0.0);
        let (r6, b6) = WaveDirector::zombie_mix(6);
        assert!((r6 - 0.28).abs() < 1e-5);
        assert!((b6 - 0.024).abs() < 1e-5);
    }

    #[test]
    fn wave_director_starts_and_clears_wave() {
        let t = Terrain::new(MAPS[0]);
        let mut rng = SeedRng::new(42);
        let mut wd = WaveDirector::new(GameModeKind::Siege);
        let mut humans = Vec::new();
        let mut vehicles = Vec::new();
        let mut helos = Vec::new();

        let ev = wd.step(3.5, 1, 0.0, 0.0, &t, &mut rng, &mut humans, &mut vehicles, &mut helos);
        assert_eq!(ev.unwrap().banner, "WAVE 1");
        assert!(!humans.is_empty());

        for h in &mut humans {
            h.alive = false;
        }
        let clear = wd.step(0.1, 1, 0.0, 0.0, &t, &mut rng, &mut humans, &mut vehicles, &mut helos).unwrap();
        assert_eq!(clear.wave_cleared, Some(1));
        assert_eq!(clear.bonus_score, 500);
    }
}
