//! 1:1 port of Siege and Zombie wave director (`assets/index.html:17044-17525`).
//! `WAVES_TO_WIN = 15`; wave clear rearms the rack, refills flares and restores +10
//! integrity; Siege prep timers are 6s (waves 1-3), 8s (4-7) and 5s (8+), Zombie 9s.

use crate::constants::DIFFS;
use crate::enemy_weapons;
use crate::entities::{EnemyHelo, Human, HumanRole, HumanState, Team, Vehicle, VehicleKind};
use crate::terrain::{SeedRng, Terrain};

pub const WAVES_TO_WIN: u16 = 15;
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
    pub rearm: bool,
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
    /// Extra rush scheduled by wave openers 1-4 (`OPENERS` in index.html:17192).
    pending_push: Option<(f32, usize, f32, f32, usize)>,
}

impl WaveDirector {
    pub fn new(mode: GameModeKind) -> Self {
        let prep = match mode {
            GameModeKind::Siege => 7.0,
            GameModeKind::Zombie => 4.0,
            GameModeKind::Story => 5.0,
        };
        Self {
            mode,
            wave_n: 0,
            phase: WavePhase::Prep,
            t: 0.0,
            prep,
            clear_t: 0.0,
            to_spawn: 0,
            spawn_cd: 0.0,
            remaining: 0,
            next_id: 1,
            pending_push: None,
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

    /// `(groups, perMin, perMax, pushTime)` for `OPENERS[n]` (`index.html:17192`).
    fn opener(n: u16) -> Option<(usize, f32, f32, f32)> {
        match n {
            1 => Some((3, 3.0, 4.5, 7.0)),
            2 => Some((4, 3.0, 5.0, 8.0)),
            3 => Some((4, 3.5, 5.5, 8.0)),
            4 => Some((5, 4.0, 6.0, 9.0)),
            _ => None,
        }
    }

    #[allow(clippy::too_many_arguments)]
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
                        rearm: false,
                    });
                }
                None
            }
            WavePhase::Fight => {
                if self.mode == GameModeKind::Zombie {
                    self.spawn_zombie_step(dt, diff, obj_x, obj_z, terrain, rng, humans);
                }

                // Opener/extra rush at the scheduled time while still in the fight.
                if let Some((at, groups, pmin, pmax, _)) = self.pending_push {
                    if self.t >= at {
                        self.pending_push = None;
                        self.spawn_groups(groups, pmin, pmax, diff, obj_x, obj_z, terrain, rng, humans);
                    }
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

                // Zombie mode: the last few always charge (simplified `hunt`), and if
                // nothing dies for 20s after they become the last handful, call the wave.
                if self.mode == GameModeKind::Zombie && self.to_spawn == 0 && self.remaining > 0 && self.remaining <= 5 {
                    self.clear_t += dt;
                    if self.clear_t > 20.0 {
                        self.clear_t = 0.0;
                        self.remaining = 0;
                    }
                } else if self.mode == GameModeKind::Zombie {
                    self.clear_t = 0.0;
                }

                if self.remaining == 0 {
                    let cleared = self.wave_n;
                    if self.mode == GameModeKind::Siege && cleared >= WAVES_TO_WIN {
                        // JS calls endMission(true, `${WAVES_TO_WIN} WAVES REPELLED`) before
                        // paying the wave bonus/rearm block.
                        return Some(WaveEvent {
                            banner: format!("{WAVES_TO_WIN} WAVES REPELLED"),
                            bonus_score: 0,
                            wave_cleared: None,
                            victory: true,
                            rearm: false,
                        });
                    }
                    let bonus = 500 * cleared as u32;
                    self.phase = WavePhase::Prep;
                    self.t = 0.0;
                    self.clear_t = 0.0;
                    self.pending_push = None;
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
                        rearm: true,
                    });
                }
                None
            }
        }
    }

    /// Port of the group loop in `waveRush`/`spawnEnemyGroup`.
    #[allow(clippy::too_many_arguments)]
    fn spawn_groups(
        &mut self,
        groups: usize,
        pmin: f32,
        pmax: f32,
        diff: usize,
        obj_x: f32,
        obj_z: f32,
        terrain: &Terrain,
        rng: &mut SeedRng,
        humans: &mut Vec<Human>,
    ) {
        let d = &DIFFS[diff.min(DIFFS.len() - 1)];
        for _ in 0..groups {
            if humans.iter().filter(|h| h.alive && h.team == Team::Enemy).count() > 230 {
                break;
            }
            let ang = rng.range(0.0, std::f32::consts::TAU);
            let dist = rng.range(160.0, 330.0);
            let gx = obj_x + ang.cos() * dist;
            let gz = obj_z + ang.sin() * dist;
            let per = ((pmin + (pmax - pmin) * rng.next_f32()) * d.enemy_max).round().max(1.0) as usize;
            for k in 0..per {
                let gun = enemy_weapons::pick_gun(rng);
                let role = if gun.heavy { HumanRole::Rpg } else if gun.rush { HumanRole::Mg } else { HumanRole::Rifle };
                let sx = gx + rng.range(-7.0, 7.0);
                let sz = gz + rng.range(-7.0, 7.0);
                let id = self.alloc_id();
                let mut h = Human::spawn_soldier(id, Team::Enemy, role, gun.key, sx, sz, terrain, diff, self.wave_n);
                h.state = if k == 0 { HumanState::Advance } else { HumanState::Idle };
                humans.push(h);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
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
        self.pending_push = None;
        let d = &DIFFS[diff.min(DIFFS.len() - 1)];

        if self.mode == GameModeKind::Zombie {
            // startZombieWave: total = round((35 + 15n + .75n²) * enemyMax)
            let total = ((35.0 + n as f32 * 15.0 + (n as f32) * (n as f32) * 0.75) * d.enemy_max).round() as usize;
            self.to_spawn = total;
            self.spawn_cd = 0.0;
            return;
        }

        let (base_groups, per_min, per_max, push) = match Self::opener(n) {
            Some((g, a, b, p)) => (g, a, b, Some(p)),
            None => (math_round(2.0 + n as f32 * 0.9).min(12.0) as usize, 3.0, (3.5 + n as f32 * 0.45).min(8.5), None),
        };
        self.spawn_groups(base_groups, per_min, per_max, diff, obj_x, obj_z, terrain, rng, humans);
        if let Some(push_at) = push {
            let groups = ((base_groups as f32 * 0.8).round() as usize).max(1);
            self.pending_push = Some((push_at, groups, per_min, per_max, n as usize));
        }

        // Vehicles from wave 5 (`startWave`, index.html:17257).
        if n >= 5 {
            let pool: &[VehicleKind] = if n < 7 {
                &[VehicleKind::Technical, VehicleKind::Truck, VehicleKind::Aa, VehicleKind::Howitzer]
            } else if n < 10 {
                &[VehicleKind::Technical, VehicleKind::Apc, VehicleKind::Aa, VehicleKind::Howitzer, VehicleKind::Bmp]
            } else {
                &[VehicleKind::Apc, VehicleKind::Tank, VehicleKind::Howitzer, VehicleKind::Zsu, VehicleKind::Bmp, VehicleKind::Aa, VehicleKind::Technical]
            };
            let vcount = (1 + ((n - 4) as f32 * 0.9).floor() as usize).min(7);
            for _ in 0..vcount {
                let kind = pool[(rng.next_f32() * pool.len() as f32) as usize % pool.len()];
                let ang = rng.range(0.0, std::f32::consts::TAU);
                let dist = rng.range(230.0, 370.0);
                let id = self.alloc_id();
                vehicles.push(Vehicle::spawn(
                    id, Team::Enemy, kind, obj_x + ang.cos() * dist, obj_z + ang.sin() * dist, terrain, n,
                ));
            }
            // Even waves bring an extra convoy (`spawnConvoy`).
            if n % 2 == 0 {
                let convoy: &[VehicleKind] = if n >= 9 {
                    &[VehicleKind::Truck, VehicleKind::Apc, VehicleKind::Tanker]
                } else {
                    &[VehicleKind::Truck, VehicleKind::Tanker, VehicleKind::Technical]
                };
                for (k, kind) in convoy.iter().enumerate() {
                    let ang = rng.range(0.0, std::f32::consts::TAU);
                    let dist = rng.range(300.0, 390.0);
                    let id = self.alloc_id();
                    vehicles.push(Vehicle::spawn(
                        id, Team::Enemy, *kind, obj_x + ang.cos() * dist + k as f32 * 8.0, obj_z + ang.sin() * dist, terrain, n,
                    ));
                }
            }
            if n % 2 == 1 || n >= 11 {
                let id = self.alloc_id();
                helos.push(EnemyHelo::spawn_hind(id, obj_x, obj_z, terrain, n));
            }
        }

        // SAM teams from wave 6: min(3, floor((n-2)/4)) (`startWave`).
        let sams = if n >= 6 { (((n - 2) / 4) as usize).min(3) } else { 0 };
        for _ in 0..sams {
            let ang = rng.range(0.0, std::f32::consts::TAU);
            let dist = rng.range(160.0, 300.0);
            let id = self.alloc_id();
            let mut h = Human::spawn_soldier(
                id, Team::Enemy, HumanRole::Sam, "sam",
                obj_x + ang.cos() * dist, obj_z + ang.sin() * dist,
                terrain, diff, n,
            );
            h.state = HumanState::Idle;
            humans.push(h);
        }
    }

    fn spawn_zombie_step(
        &mut self,
        dt: f32,
        diff: usize,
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
        if self.spawn_cd > 0.0 || humans.iter().filter(|h| h.alive && h.team == Team::Enemy).count() > ZOMBIE_ALIVE_CAP {
            return;
        }
        let batch_nominal = (6.0 + rng.next_f32() * 4.0 + self.wave_n as f32 * 0.5).round() as usize;
        let batch = self.to_spawn.min(batch_nominal).min(ZOMBIE_ALIVE_CAP.saturating_sub(alive_z).max(1));
        let (runner_p, brute_p) = Self::zombie_mix(self.wave_n);
        let d = &DIFFS[diff.min(DIFFS.len() - 1)];
        let hp_scale = 0.75 + 0.25 * d.enemy_max;
        let sp_scale = if diff == 2 { 1.12 } else if diff == 0 { 0.9 } else { 1.0 };
        let dmg_scale = if diff == 2 { 1.25 } else if diff == 0 { 0.75 } else { 1.0 };
        let mut made = 0usize;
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
            let mut z = Human::spawn_zombie(
                id, role, self.wave_n,
                obj_x + ang.cos() * dist, obj_z + ang.sin() * dist,
                terrain, rng,
            );
            z.max_hp = (z.max_hp * hp_scale).round().max(1.0);
            z.hp = z.max_hp;
            z.speed *= sp_scale;
            z.atk_dmg *= dmg_scale;
            humans.push(z);
            made += 1;
        }
        self.to_spawn = self.to_spawn.saturating_sub(made);
        self.spawn_cd = (1.8 - self.wave_n as f32 * 0.08).max(0.5) * (0.8 + rng.next_f32() * 0.4);
    }
}

fn math_round(x: f32) -> f32 {
    x.round()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::MAPS;

    #[test]
    fn constants_match_private_game() {
        assert_eq!(WAVES_TO_WIN, 15);
        assert_eq!(ZOMBIE_ALIVE_CAP, 260);
        assert_eq!(WaveDirector::new(GameModeKind::Siege).prep, 7.0);
        assert_eq!(WaveDirector::new(GameModeKind::Zombie).prep, 4.0);
    }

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
    fn wave_director_starts_and_clears_wave_with_rearm() {
        let t = Terrain::new(MAPS[0]);
        let mut rng = SeedRng::new(42);
        let mut wd = WaveDirector::new(GameModeKind::Siege);
        let mut humans = Vec::new();
        let mut vehicles = Vec::new();
        let mut helos = Vec::new();

        let ev = wd.step(7.5, 1, 0.0, 0.0, &t, &mut rng, &mut humans, &mut vehicles, &mut helos);
        assert_eq!(ev.unwrap().banner, "WAVE 1");
        assert!(!humans.is_empty());
        // Wave 1 is an opener: 3 groups now, plus a scheduled push at 7s.
        assert!(wd.pending_push.is_some());
        // Every spawned hostile carries a real EWEAP gun.
        for h in &humans {
            assert!(enemy_weapons::EWEAP.iter().any(|w| w.key == h.gun));
        }

        for h in &mut humans {
            h.alive = false;
        }
        let clear = wd.step(0.1, 1, 0.0, 0.0, &t, &mut rng, &mut humans, &mut vehicles, &mut helos).unwrap();
        assert_eq!(clear.wave_cleared, Some(1));
        assert_eq!(clear.bonus_score, 500);
        assert!(clear.rearm);
        assert_eq!(wd.phase, WavePhase::Prep);
        assert_eq!(wd.prep, 6.0);
    }

    #[test]
    fn zombie_wave_total_matches_js_formula() {
        let t = Terrain::new(MAPS[0]);
        let mut rng = SeedRng::new(9);
        let mut wd = WaveDirector::new(GameModeKind::Zombie);
        let mut humans = Vec::new();
        let mut vehicles = Vec::new();
        let mut helos = Vec::new();
        wd.step(4.5, 1, 0.0, 0.0, &t, &mut rng, &mut humans, &mut vehicles, &mut helos);
        // REGULAR enemyMax = 1.0 => wave 1 total = 35 + 15 + .75 = 50.75 -> 51
        assert_eq!(wd.to_spawn + humans.len(), 51);
        assert!(humans.iter().all(|h| h.is_zombie()));
    }
}
