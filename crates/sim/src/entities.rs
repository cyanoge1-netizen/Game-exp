//! Pure Rust entity state and AI movement/combat simulation
//! ported from `assets/index.html:12171-14093` and `17511-17525`.

use crate::constants::DIFFS;
use crate::terrain::{SeedRng, Terrain};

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
    Cover,
    Flee,
    Charge,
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
}

impl Human {
    pub fn is_zombie(&self) -> bool {
        matches!(self.role, HumanRole::ZombieWalker | HumanRole::ZombieRunner | HumanRole::ZombieBrute)
    }

    pub fn spawn_soldier(id: u32, team: Team, role: HumanRole, x: f32, z: f32, terrain: &Terrain, diff: usize, wave: u16) -> Self {
        let d = &DIFFS[diff.min(DIFFS.len() - 1)];
        let max_hp = match team {
            Team::Friendly => d.friendly_hp,
            Team::Enemy => if role == HumanRole::Sam { 90.0 } else { 100.0 },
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
        }
    }

    pub fn spawn_zombie(id: u32, role: HumanRole, wave: u16, x: f32, z: f32, terrain: &Terrain, rng: &mut SeedRng) -> Self {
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
        }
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

/// Step ground units toward the objective/compound while respecting water depth.
pub fn step_humans(humans: &mut [Human], dt: f32, obj_x: f32, obj_z: f32, terrain: &Terrain) {
    let mut friendly_damage = 0.0_f32;
    let mut friendly_idx: Option<usize> = None;
    for (i, h) in humans.iter().enumerate() {
        if h.alive && h.team == Team::Friendly {
            friendly_idx = Some(i);
            break;
        }
    }
    let goal = friendly_idx.map(|i| (humans[i].x, humans[i].z)).unwrap_or((obj_x, obj_z));

    for h in humans.iter_mut() {
        if !h.alive {
            continue;
        }
        h.suppress = (h.suppress - dt).max(0.0);
        h.atk_cd = (h.atk_cd - dt).max(0.0);
        if h.team != Team::Enemy {
            continue;
        }
        let (tx, tz) = match h.state {
            HumanState::Flee => {
                h.state_t -= dt;
                if h.state_t <= 0.0 {
                    h.state = if h.is_zombie() { HumanState::Charge } else { HumanState::Advance };
                }
                let fx = h.x - h.flee_from[0];
                let fz = h.z - h.flee_from[1];
                (h.x + fx, h.z + fz)
            }
            _ => goal,
        };
        let dx = tx - h.x;
        let dz = tz - h.z;
        let d = (dx * dx + dz * dz).sqrt();
        if d > 1.8 {
            let sp = h.speed * if h.suppress > 0.0 && !h.is_zombie() { 0.45 } else { 1.0 };
            let nx = h.x + (dx / d) * sp * dt;
            let nz = h.z + (dz / d) * sp * dt;
            if !terrain.too_deep(h.x, h.z, nx, nz) {
                h.vx = (dx / d) * sp;
                h.vz = (dz / d) * sp;
                h.x = nx;
                h.z = nz;
                h.y = terrain.ground_h(nx, nz);
                h.yaw = dz.atan2(dx);
            }
        } else if h.is_zombie() && h.atk_cd <= 0.0 {
            h.atk_cd = h.melee_cd;
            friendly_damage += h.atk_dmg;
        }
    }

    if friendly_damage > 0.0 {
        if let Some(fi) = friendly_idx {
            humans[fi].damage(friendly_damage);
        }
    }
}

/// Step ground vehicles slowly toward the combat area.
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
