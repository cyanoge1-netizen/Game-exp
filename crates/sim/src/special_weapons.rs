//! 1:1 port of `ZEUS_LEVELS`, all 9 `WILD` experimental weapons, Zombie mode starter/special
//! ordnance, and the 27 Mystery Box `GUNS` (`assets/index.html:9687-9995`, `10096-10356`).

use crate::constants::WeaponKind;

#[derive(Debug, Clone, Copy)]
pub struct ZeusLevel {
    pub name: &'static str,
    pub r: f32,
    pub dmg_mul: f32,
    pub heat: f32,
    pub fov: f32,
    pub tone: f32,
    pub gain: f32,
}

pub const ZEUS_LEVELS: [ZeusLevel; 5] = [
    ZeusLevel { name: "PROBE", r: 4.0, dmg_mul: 0.30, heat: 0.050, fov: 2.4, tone: 2.30, gain: 0.32 },
    ZeusLevel { name: "LANCE", r: 9.0, dmg_mul: 0.65, heat: 0.080, fov: 4.0, tone: 1.50, gain: 0.42 },
    ZeusLevel { name: "BREACH", r: 16.0, dmg_mul: 1.00, heat: 0.115, fov: 6.5, tone: 1.00, gain: 0.52 },
    ZeusLevel { name: "SIEGE", r: 26.0, dmg_mul: 1.60, heat: 0.165, fov: 10.0, tone: 0.66, gain: 0.62 },
    ZeusLevel { name: "JUDGEMENT", r: 40.0, dmg_mul: 2.40, heat: 0.260, fov: 15.0, tone: 0.42, gain: 0.75 },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WildSpecial {
    Beam,
    KineticRail,
    ChainArc,
    Singularity,
    IonStrike,
    Cryo,
    Emp,
    Swarm,
    GravityInvert,
}

#[derive(Debug, Clone, Copy)]
pub struct WildWeaponSpec {
    pub key: &'static str,
    pub name: &'static str,
    pub full: &'static str,
    pub kind: WeaponKind,
    pub special: WildSpecial,
    pub fov: f32,
    pub rate: f32,
    pub spread: f32,
    pub speed: f32,
    pub tof: f32,
    pub mag: u16,
    pub reload: f32,
    pub heat_per: f32,
    pub blast_r: f32,
    pub dmg: f32,
    pub vdmg: [f32; 3],
    pub bdmg: f32,
    pub fling: f32,
    pub shake: f32,
    pub flash: f32,
    pub charge_secs: f32,
    pub color: [f32; 3],
}

pub const WILD_WEAPONS: [WildWeaponSpec; 9] = [
    WildWeaponSpec { key: "zeus", name: "ZEUS", full: "ZEUS-9 ORBITAL LASER", kind: WeaponKind::Beam, special: WildSpecial::Beam, fov: 6.0, rate: 0.0, spread: 0.0, speed: 1.0, tof: 0.0, mag: 0, reload: 0.0, heat_per: 0.0, blast_r: 16.0, dmg: 1500.0, vdmg: [2200.0, 1500.0, 1100.0], bdmg: 1400.0, fling: 4.0, shake: 0.25, flash: 0.05, charge_secs: 0.85, color: [0.55, 0.85, 1.0] },
    WildWeaponSpec { key: "rail", name: "RAILGUN", full: "MAC-7 KINETIC RAILGUN", kind: WeaponKind::Shell, special: WildSpecial::KineticRail, fov: 7.0, rate: 0.22, spread: 0.0002, speed: 6000.0, tof: 0.0, mag: 1, reload: 7.0, heat_per: 0.0, blast_r: 44.0, dmg: 1600.0, vdmg: [3200.0, 3000.0, 2800.0], bdmg: 5200.0, fling: 34.0, shake: 3.0, flash: 0.45, charge_secs: 1.7, color: [1.0, 0.82, 0.5] },
    WildWeaponSpec { key: "arc", name: "ARC", full: "TESLA ARC CANNON", kind: WeaponKind::Arc, special: WildSpecial::ChainArc, fov: 5.0, rate: 1.7, spread: 0.0012, speed: 1.0, tof: 0.0, mag: 0, reload: 0.0, heat_per: 0.13, blast_r: 7.0, dmg: 460.0, vdmg: [420.0, 200.0, 90.0], bdmg: 20.0, fling: 7.0, shake: 0.1, flash: 0.06, charge_secs: 0.5, color: [0.68, 0.92, 1.0] },
    WildWeaponSpec { key: "singularity", name: "SINGULARITY", full: "SINGULARITY CHARGE", kind: WeaponKind::Bomb, special: WildSpecial::Singularity, fov: 11.0, rate: 1.0, spread: 0.0, speed: 300.0, tof: 7.0, mag: 1, reload: 32.0, heat_per: 0.0, blast_r: 48.0, dmg: 1300.0, vdmg: [2400.0, 2200.0, 2000.0], bdmg: 3200.0, fling: 30.0, shake: 2.2, flash: 0.30, charge_secs: 2.4, color: [0.72, 0.5, 1.0] },
    WildWeaponSpec { key: "ion", name: "ION STRIKE", full: "ION BOMBARDMENT · ORBITAL", kind: WeaponKind::Strike, special: WildSpecial::IonStrike, fov: 15.0, rate: 1.0, spread: 0.0, speed: 1.0, tof: 0.0, mag: 2, reload: 26.0, heat_per: 0.0, blast_r: 24.0, dmg: 800.0, vdmg: [1400.0, 1000.0, 800.0], bdmg: 1200.0, fling: 20.0, shake: 1.2, flash: 0.25, charge_secs: 1.4, color: [0.5, 0.85, 1.0] },
    WildWeaponSpec { key: "cryo", name: "CRYO", full: "CL-4 CRYOGENIC LANCE", kind: WeaponKind::Shell, special: WildSpecial::Cryo, fov: 8.0, rate: 0.6, spread: 0.0004, speed: 900.0, tof: 0.0, mag: 3, reload: 11.0, heat_per: 0.0, blast_r: 28.0, dmg: 460.0, vdmg: [900.0, 700.0, 480.0], bdmg: 90.0, fling: 5.0, shake: 0.5, flash: 0.12, charge_secs: 1.1, color: [0.72, 0.94, 1.0] },
    WildWeaponSpec { key: "emp", name: "EMP", full: "EMP BURST PROJECTOR", kind: WeaponKind::Shell, special: WildSpecial::Emp, fov: 14.0, rate: 0.4, spread: 0.0004, speed: 1100.0, tof: 0.0, mag: 2, reload: 22.0, heat_per: 0.0, blast_r: 115.0, dmg: 45.0, vdmg: [700.0, 500.0, 340.0], bdmg: 0.0, fling: 2.0, shake: 0.7, flash: 0.40, charge_secs: 1.6, color: [0.45, 0.72, 1.0] },
    WildWeaponSpec { key: "swarm", name: "SWARM", full: "HK-9 DRONE SWARM CANISTER", kind: WeaponKind::Shell, special: WildSpecial::Swarm, fov: 10.0, rate: 0.5, spread: 0.0006, speed: 520.0, tof: 0.0, mag: 2, reload: 24.0, heat_per: 0.0, blast_r: 9.0, dmg: 300.0, vdmg: [520.0, 360.0, 240.0], bdmg: 70.0, fling: 9.0, shake: 0.25, flash: 0.06, charge_secs: 0.9, color: [0.6, 1.0, 0.72] },
    WildWeaponSpec { key: "grav", name: "INVERTER", full: "GRAVITY INVERTER", kind: WeaponKind::Shell, special: WildSpecial::GravityInvert, fov: 14.0, rate: 0.35, spread: 0.0004, speed: 700.0, tof: 0.0, mag: 1, reload: 28.0, heat_per: 0.0, blast_r: 95.0, dmg: 150.0, vdmg: [520.0, 380.0, 260.0], bdmg: 500.0, fling: 30.0, shake: 1.6, flash: 0.22, charge_secs: 2.0, color: [1.0, 0.5, 0.9] },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZombieGunClass {
    Starter,
    Junk,
    Special,
    GrenadeLauncher,
    Launcher,
    Sniper,
}

#[derive(Debug, Clone, Copy)]
pub struct ZombieWeaponSpec {
    pub key: &'static str,
    pub name: &'static str,
    pub full: &'static str,
    pub cls: ZombieGunClass,
    pub rate: f32,
    pub mag: u16,
    pub reload: f32,
    pub dmg: f32,
    pub blast_r: f32,
    pub speed: f32,
    pub rare: bool,
}

pub const ZOMBIE_STARTERS: [ZombieWeaponSpec; 8] = [
    ZombieWeaponSpec { key: "m240", name: "M240", full: "M240 7.62 LIGHT MG", cls: ZombieGunClass::Starter, rate: 7.0, mag: 0, reload: 0.0, dmg: 75.0, blast_r: 1.1, speed: 900.0, rare: false },
    ZombieWeaponSpec { key: "m2", name: ".50 CAL", full: "M2 BROWNING HMG", cls: ZombieGunClass::Starter, rate: 4.5, mag: 0, reload: 0.0, dmg: 115.0, blast_r: 1.6, speed: 880.0, rare: false },
    ZombieWeaponSpec { key: "mk19", name: "MK19", full: "MK19 40MM GRENADE LAUNCHER", cls: ZombieGunClass::Starter, rate: 1.8, mag: 6, reload: 4.5, dmg: 110.0, blast_r: 3.4, speed: 220.0, rare: false },
    ZombieWeaponSpec { key: "flaregun", name: "FLARE GUN", full: "M8 SIGNAL PISTOL", cls: ZombieGunClass::Junk, rate: 1.1, mag: 4, reload: 3.4, dmg: 110.0, blast_r: 3.0, speed: 200.0, rare: false },
    ZombieWeaponSpec { key: "spud", name: "SPUD CANNON", full: "PVC POTATO CANNON, HOME-MADE", cls: ZombieGunClass::Junk, rate: 0.7, mag: 1, reload: 2.6, dmg: 280.0, blast_r: 2.2, speed: 150.0, rare: false },
    ZombieWeaponSpec { key: "garand", name: "M1 GARAND", full: "M1 GARAND", cls: ZombieGunClass::Junk, rate: 2.4, mag: 8, reload: 3.0, dmg: 300.0, blast_r: 1.2, speed: 850.0, rare: false },
    ZombieWeaponSpec { key: "twin134", name: "TWIN M134", full: "TWIN M134 MINIGUNS", cls: ZombieGunClass::Special, rate: 56.0, mag: 0, reload: 0.0, dmg: 170.0, blast_r: 2.6, speed: 950.0, rare: true },
    ZombieWeaponSpec { key: "tb105", name: "TB-105", full: "105MM THERMOBARIC ROUND", cls: ZombieGunClass::Special, rate: 0.3, mag: 1, reload: 5.2, dmg: 800.0, blast_r: 34.0, speed: 520.0, rare: true },
];

pub const MYSTERY_BOX_GUNS: [ZombieWeaponSpec; 27] = [
    // Grenade launchers
    ZombieWeaponSpec { key: "m79", name: "M79 THUMPER", full: "M79 GRENADE LAUNCHER · 1961", cls: ZombieGunClass::GrenadeLauncher, rate: 0.8, mag: 1, reload: 2.6, dmg: 230.0, blast_r: 4.2, speed: 200.0, rare: false },
    ZombieWeaponSpec { key: "m203", name: "M203", full: "M203 UNDER-BARREL LAUNCHER · 1969", cls: ZombieGunClass::GrenadeLauncher, rate: 0.8, mag: 1, reload: 2.4, dmg: 220.0, blast_r: 4.2, speed: 200.0, rare: false },
    ZombieWeaponSpec { key: "gp25", name: "GP-25", full: "GP-25 KOSTYOR · 1978", cls: ZombieGunClass::GrenadeLauncher, rate: 0.85, mag: 1, reload: 2.4, dmg: 215.0, blast_r: 4.2, speed: 200.0, rare: false },
    ZombieWeaponSpec { key: "knee", name: "TYPE 89 KNEE MORTAR", full: "TYPE 89 GRENADE DISCHARGER · 1929", cls: ZombieGunClass::GrenadeLauncher, rate: 0.6, mag: 1, reload: 3.0, dmg: 260.0, blast_r: 5.0, speed: 150.0, rare: false },
    ZombieWeaponSpec { key: "chinalake", name: "CHINA LAKE", full: "CHINA LAKE PUMP-ACTION · 1968", cls: ZombieGunClass::GrenadeLauncher, rate: 1.3, mag: 4, reload: 4.5, dmg: 225.0, blast_r: 4.2, speed: 200.0, rare: true },
    ZombieWeaponSpec { key: "m32", name: "M32 MGL", full: "M32 SIX-SHOT LAUNCHER · 2005", cls: ZombieGunClass::GrenadeLauncher, rate: 2.2, mag: 6, reload: 5.5, dmg: 220.0, blast_r: 4.2, speed: 200.0, rare: true },
    // Rockets & recoilless rifles
    ZombieWeaponSpec { key: "bazooka", name: "BAZOOKA", full: "M1A1 BAZOOKA · 1943", cls: ZombieGunClass::Launcher, rate: 0.5, mag: 1, reload: 4.5, dmg: 600.0, blast_r: 7.5, speed: 170.0, rare: false },
    ZombieWeaponSpec { key: "panzerfaust", name: "PANZERFAUST", full: "PANZERFAUST 60 · 1944", cls: ZombieGunClass::Launcher, rate: 0.5, mag: 1, reload: 4.0, dmg: 650.0, blast_r: 8.0, speed: 150.0, rare: false },
    ZombieWeaponSpec { key: "piat", name: "PIAT", full: "PIAT · 1942", cls: ZombieGunClass::Launcher, rate: 0.4, mag: 1, reload: 5.0, dmg: 560.0, blast_r: 7.5, speed: 140.0, rare: false },
    ZombieWeaponSpec { key: "rpg2", name: "RPG-2", full: "RPG-2 · 1949", cls: ZombieGunClass::Launcher, rate: 0.45, mag: 1, reload: 4.6, dmg: 600.0, blast_r: 7.5, speed: 160.0, rare: false },
    ZombieWeaponSpec { key: "law", name: "M72 LAW", full: "M72 LAW · 1963", cls: ZombieGunClass::Launcher, rate: 0.5, mag: 1, reload: 3.6, dmg: 600.0, blast_r: 7.5, speed: 220.0, rare: false },
    ZombieWeaponSpec { key: "pschreck", name: "PANZERSCHRECK", full: "PANZERSCHRECK · 1943", cls: ZombieGunClass::Launcher, rate: 0.45, mag: 1, reload: 4.6, dmg: 700.0, blast_r: 8.5, speed: 220.0, rare: true },
    ZombieWeaponSpec { key: "superbaz", name: "SUPER BAZOOKA", full: "M20 SUPER BAZOOKA · 1950", cls: ZombieGunClass::Launcher, rate: 0.45, mag: 1, reload: 4.4, dmg: 720.0, blast_r: 8.5, speed: 220.0, rare: true },
    ZombieWeaponSpec { key: "rpg7", name: "RPG-7", full: "RPG-7 · 1961", cls: ZombieGunClass::Launcher, rate: 0.45, mag: 1, reload: 4.2, dmg: 700.0, blast_r: 8.5, speed: 220.0, rare: true },
    ZombieWeaponSpec { key: "m67", name: "M67 RECOILLESS", full: "M67 RECOILLESS RIFLE · 1959", cls: ZombieGunClass::Launcher, rate: 0.4, mag: 1, reload: 5.5, dmg: 800.0, blast_r: 9.5, speed: 300.0, rare: true },
    ZombieWeaponSpec { key: "at4", name: "AT4", full: "AT4 · 1987", cls: ZombieGunClass::Launcher, rate: 0.5, mag: 1, reload: 4.0, dmg: 720.0, blast_r: 8.5, speed: 220.0, rare: true },
    ZombieWeaponSpec { key: "smaw", name: "SMAW", full: "MK 153 SMAW · 1984", cls: ZombieGunClass::Launcher, rate: 0.5, mag: 1, reload: 4.2, dmg: 760.0, blast_r: 9.0, speed: 220.0, rare: true },
    ZombieWeaponSpec { key: "rpg29", name: "RPG-29", full: "RPG-29 VAMPIR · 1989", cls: ZombieGunClass::Launcher, rate: 0.4, mag: 1, reload: 5.0, dmg: 850.0, blast_r: 10.0, speed: 220.0, rare: true },
    ZombieWeaponSpec { key: "carlg", name: "CARL GUSTAF", full: "CARL GUSTAF M4 · 2014", cls: ZombieGunClass::Launcher, rate: 0.6, mag: 1, reload: 3.6, dmg: 760.0, blast_r: 9.0, speed: 220.0, rare: true },
    ZombieWeaponSpec { key: "salvo", name: "ROCKET POD", full: "LAU-68 SEVEN-ROCKET POD", cls: ZombieGunClass::Launcher, rate: 5.0, mag: 7, reload: 7.0, dmg: 420.0, blast_r: 7.0, speed: 320.0, rare: true },
    // Sniper rifles
    ZombieWeaponSpec { key: "moisin_pu", name: "MOSIN PU", full: "MOSIN-NAGANT PU · 1942", cls: ZombieGunClass::Sniper, rate: 0.8, mag: 5, reload: 3.8, dmg: 700.0, blast_r: 1.1, speed: 900.0, rare: false },
    ZombieWeaponSpec { key: "k98zf", name: "KAR98K SCOPED", full: "KAR98K ZF39 · 1939", cls: ZombieGunClass::Sniper, rate: 0.8, mag: 5, reload: 3.6, dmg: 700.0, blast_r: 1.1, speed: 900.0, rare: false },
    ZombieWeaponSpec { key: "svd", name: "DRAGUNOV SVD", full: "DRAGUNOV SVD · 1963", cls: ZombieGunClass::Sniper, rate: 1.6, mag: 10, reload: 3.2, dmg: 600.0, blast_r: 1.1, speed: 900.0, rare: false },
    ZombieWeaponSpec { key: "m24", name: "M24 SWS", full: "M24 SNIPER SYSTEM · 1988", cls: ZombieGunClass::Sniper, rate: 0.85, mag: 5, reload: 3.6, dmg: 760.0, blast_r: 1.1, speed: 900.0, rare: false },
    ZombieWeaponSpec { key: "awm", name: "AWM", full: "AI AWM .338 LAPUA · 1996", cls: ZombieGunClass::Sniper, rate: 0.75, mag: 5, reload: 3.8, dmg: 1000.0, blast_r: 1.1, speed: 900.0, rare: true },
    ZombieWeaponSpec { key: "m200", name: "CHEYTAC M200", full: "M200 INTERVENTION · 2001", cls: ZombieGunClass::Sniper, rate: 0.7, mag: 7, reload: 4.0, dmg: 1150.0, blast_r: 1.1, speed: 900.0, rare: true },
    ZombieWeaponSpec { key: "barrett", name: "BARRETT M82", full: "BARRETT M82A1 .50 BMG · 1982", cls: ZombieGunClass::Sniper, rate: 1.2, mag: 10, reload: 4.2, dmg: 1500.0, blast_r: 1.3, speed: 900.0, rare: true },
];

pub fn wild_by_key(key: &str) -> Option<&'static WildWeaponSpec> {
    WILD_WEAPONS.iter().find(|w| w.key == key)
}

pub fn roll_mystery_box(prefer_rare: bool, roll01: f32) -> &'static ZombieWeaponSpec {
    let pool: Vec<&ZombieWeaponSpec> = MYSTERY_BOX_GUNS.iter().filter(|g| g.rare == prefer_rare).collect();
    let idx = ((roll01.clamp(0.0, 0.9999)) * pool.len() as f32) as usize;
    pool[idx]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wild_and_mystery_tables_are_complete() {
        assert_eq!(WILD_WEAPONS.len(), 9);
        assert_eq!(ZOMBIE_STARTERS.len(), 8);
        assert_eq!(MYSTERY_BOX_GUNS.len(), 27);
        assert_eq!(wild_by_key("zeus").unwrap().charge_secs, 0.85);
        assert!(roll_mystery_box(true, 0.5).rare);
        assert!(!roll_mystery_box(false, 0.5).rare);
    }
}
