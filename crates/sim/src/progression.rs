//! 1:1 port of ranks, XP, crates, pity, scrap crafting, and cosmetic locker
//! (`assets/index.html:25189-25590`). Zero DOM dependencies.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::constants::{CRATE_ODDS_GOLD, CRATE_ODDS_STD, CRATE_PITY_LIMIT, SAVE_KEY_LOCKER};
use crate::terrain::SeedRng;

#[derive(Debug, Clone, Copy)]
pub struct RankSpec {
    pub from_level: u32,
    pub name: &'static str,
    pub short: &'static str,
    pub insignia: &'static str,
}

pub const RANKS: [RankSpec; 19] = [
    RankSpec { from_level: 1, name: "Airman Basic", short: "AB", insignia: "none" },
    RankSpec { from_level: 2, name: "Airman", short: "Amn", insignia: "c1" },
    RankSpec { from_level: 3, name: "Airman First Class", short: "A1C", insignia: "c2" },
    RankSpec { from_level: 5, name: "Senior Airman", short: "SrA", insignia: "c3" },
    RankSpec { from_level: 7, name: "Staff Sergeant", short: "SSgt", insignia: "c3r1" },
    RankSpec { from_level: 10, name: "Technical Sergeant", short: "TSgt", insignia: "c3r2" },
    RankSpec { from_level: 13, name: "Master Sergeant", short: "MSgt", insignia: "c3r3" },
    RankSpec { from_level: 16, name: "Senior Master Sergeant", short: "SMSgt", insignia: "c3r4" },
    RankSpec { from_level: 20, name: "Chief Master Sergeant", short: "CMSgt", insignia: "c3r4s" },
    RankSpec { from_level: 25, name: "Second Lieutenant", short: "2d Lt", insignia: "bar-g" },
    RankSpec { from_level: 30, name: "First Lieutenant", short: "1st Lt", insignia: "bar-s" },
    RankSpec { from_level: 36, name: "Captain", short: "Capt", insignia: "bars" },
    RankSpec { from_level: 43, name: "Major", short: "Maj", insignia: "leaf-g" },
    RankSpec { from_level: 50, name: "Lieutenant Colonel", short: "Lt Col", insignia: "leaf-s" },
    RankSpec { from_level: 60, name: "Colonel", short: "Col", insignia: "eagle" },
    RankSpec { from_level: 72, name: "Brigadier General", short: "Brig Gen", insignia: "star1" },
    RankSpec { from_level: 85, name: "Major General", short: "Maj Gen", insignia: "star2" },
    RankSpec { from_level: 100, name: "Lieutenant General", short: "Lt Gen", insignia: "star3" },
    RankSpec { from_level: 120, name: "General", short: "Gen", insignia: "star4" },
];

pub fn rank_of(level: u32) -> &'static RankSpec {
    let lvl = level.max(1);
    let mut i = 0;
    while i + 1 < RANKS.len() && lvl >= RANKS[i + 1].from_level {
        i += 1;
    }
    &RANKS[i]
}

#[derive(Debug, Clone, Copy)]
pub struct RaritySpec {
    pub key: &'static str,
    pub dupe_scrap: u32,
    pub craft_cost: u32,
}

pub const RARITY: [RaritySpec; 5] = [
    RaritySpec { key: "common", dupe_scrap: 25, craft_cost: 60 },
    RaritySpec { key: "rare", dupe_scrap: 60, craft_cost: 150 },
    RaritySpec { key: "epic", dupe_scrap: 150, craft_cost: 400 },
    RaritySpec { key: "legendary", dupe_scrap: 400, craft_cost: 900 },
    RaritySpec { key: "ultra", dupe_scrap: 1200, craft_cost: 4000 },
];

#[derive(Debug, Clone, Copy)]
pub struct CosmeticSpec {
    pub id: &'static str,
    pub cat: &'static str,
    pub rarity: i8, // -1 = free default, 0..=4 indexes RARITY
    pub name: &'static str,
}

pub const COSMETICS: &[CosmeticSpec] = &[
    CosmeticSpec { id: "pal.std", cat: "pal", rarity: -1, name: "Standard" },
    CosmeticSpec { id: "pal.nvg", cat: "pal", rarity: 0, name: "Night Vision" },
    CosmeticSpec { id: "pal.amber", cat: "pal", rarity: 0, name: "Amber Scope" },
    CosmeticSpec { id: "pal.sepia", cat: "pal", rarity: 1, name: "Sepia Dust" },
    CosmeticSpec { id: "pal.arctic", cat: "pal", rarity: 1, name: "Arctic" },
    CosmeticSpec { id: "pal.iron", cat: "pal", rarity: 2, name: "Ironbow" },
    CosmeticSpec { id: "pal.rainbow", cat: "pal", rarity: 3, name: "Rainbow HC" },
    CosmeticSpec { id: "foe.std", cat: "foe", rarity: -1, name: "Natural heat" },
    CosmeticSpec { id: "foe.red", cat: "foe", rarity: 0, name: "Hunter Red" },
    CosmeticSpec { id: "foe.toxic", cat: "foe", rarity: 0, name: "Toxic Green" },
    CosmeticSpec { id: "foe.cobalt", cat: "foe", rarity: 0, name: "Cobalt" },
    CosmeticSpec { id: "foe.ember", cat: "foe", rarity: 1, name: "Ember" },
    CosmeticSpec { id: "foe.uv", cat: "foe", rarity: 1, name: "Ultraviolet" },
    CosmeticSpec { id: "foe.ice", cat: "foe", rarity: 1, name: "Ice" },
    CosmeticSpec { id: "foe.magenta", cat: "foe", rarity: 2, name: "Magenta" },
    CosmeticSpec { id: "foe.pulse", cat: "foe", rarity: 2, name: "Heartbeat" },
    CosmeticSpec { id: "foe.inferno", cat: "foe", rarity: 3, name: "Inferno" },
    CosmeticSpec { id: "foe.prism", cat: "foe", rarity: 3, name: "Prism" },
    CosmeticSpec { id: "hud.std", cat: "hud", rarity: -1, name: "Phosphor" },
    CosmeticSpec { id: "hud.mint", cat: "hud", rarity: 0, name: "Mint" },
    CosmeticSpec { id: "hud.amber", cat: "hud", rarity: 1, name: "Amber CRT" },
    CosmeticSpec { id: "hud.gold", cat: "hud", rarity: 3, name: "Gold Plate" },
    CosmeticSpec { id: "wild.zeus", cat: "wild", rarity: 4, name: "ZEUS" },
    CosmeticSpec { id: "wild.rail", cat: "wild", rarity: 4, name: "RAILGUN" },
    CosmeticSpec { id: "wild.arc", cat: "wild", rarity: 4, name: "ARC" },
    CosmeticSpec { id: "wild.singularity", cat: "wild", rarity: 4, name: "SINGULARITY" },
    CosmeticSpec { id: "wild.ion", cat: "wild", rarity: 4, name: "ION STRIKE" },
    CosmeticSpec { id: "wild.cryo", cat: "wild", rarity: 4, name: "CRYO" },
    CosmeticSpec { id: "wild.emp", cat: "wild", rarity: 4, name: "EMP" },
    CosmeticSpec { id: "wild.swarm", cat: "wild", rarity: 4, name: "SWARM" },
    CosmeticSpec { id: "wild.grav", cat: "wild", rarity: 4, name: "INVERTER" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrateKind {
    Std,
    Gold,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockerSave {
    pub v: u32,
    pub xp: u32,
    pub level: u32,
    pub total_xp: u64,
    pub crates_std: u32,
    pub crates_gold: u32,
    pub scrap: u32,
    pub owned: BTreeSet<String>,
    pub equip: BTreeMap<String, String>,
    pub pity: u32,
    pub opened: u32,
    pub missions: u32,
    pub wins: BTreeSet<String>,
}

impl Default for LockerSave {
    fn default() -> Self {
        let mut owned = BTreeSet::new();
        let mut equip = BTreeMap::new();
        for c in COSMETICS {
            if c.rarity < 0 {
                owned.insert(c.id.to_string());
                equip.insert(c.cat.to_string(), c.id.to_string());
            }
        }
        Self {
            v: 1,
            xp: 0,
            level: 1,
            total_xp: 0,
            crates_std: 0,
            crates_gold: 0,
            scrap: 0,
            owned,
            equip,
            pity: 0,
            opened: 0,
            missions: 0,
            wins: BTreeSet::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CrateDrop {
    pub item_id: String,
    pub rarity: usize,
    pub dupe: bool,
    pub scrap: u32,
}

impl LockerSave {
    pub fn level_cost(level: u32) -> u32 {
        (800 + 200 * level.saturating_sub(1)).min(2400)
    }

    pub fn crate_for_level(level: u32) -> CrateKind {
        if level % 5 == 0 { CrateKind::Gold } else { CrateKind::Std }
    }

    pub fn grant_xp(&mut self, amount: u32, first_win_key: Option<&str>) -> Vec<(u32, CrateKind)> {
        let mut ups = Vec::new();
        self.xp += amount;
        self.total_xp += amount as u64;
        self.missions += 1;
        if let Some(k) = first_win_key {
            self.wins.insert(k.to_string());
        }
        while self.xp >= Self::level_cost(self.level) {
            self.xp -= Self::level_cost(self.level);
            self.level += 1;
            let kind = Self::crate_for_level(self.level);
            match kind {
                CrateKind::Std => self.crates_std += 1,
                CrateKind::Gold => self.crates_gold += 1,
            }
            ups.push((self.level, kind));
        }
        ups
    }

    pub fn open_crate(&mut self, kind: CrateKind, rng: &mut SeedRng) -> Option<CrateDrop> {
        match kind {
            CrateKind::Std if self.crates_std == 0 => return None,
            CrateKind::Gold if self.crates_gold == 0 => return None,
            CrateKind::Std => self.crates_std -= 1,
            CrateKind::Gold => self.crates_gold -= 1,
        }
        let mut odds = match kind {
            CrateKind::Std => CRATE_ODDS_STD,
            CrateKind::Gold => CRATE_ODDS_GOLD,
        };
        if kind == CrateKind::Std && self.pity >= CRATE_PITY_LIMIT {
            odds[0] = 0.0;
            odds[1] = 0.0;
        }
        let total: f32 = odds.iter().sum();
        let mut x = rng.next_f32() * total;
        let mut r = 0usize;
        while r + 1 < odds.len() && x >= odds[r] {
            x -= odds[r];
            r += 1;
        }
        let pool: Vec<&CosmeticSpec> = COSMETICS.iter().filter(|c| c.rarity == r as i8).collect();
        let mut chosen = pool[(rng.next_f32() * pool.len() as f32) as usize % pool.len()];
        if self.owned.contains(chosen.id) {
            let missing: Vec<&CosmeticSpec> = pool.iter().copied().filter(|c| !self.owned.contains(c.id)).collect();
            if kind == CrateKind::Gold && !missing.is_empty() {
                chosen = missing[(rng.next_f32() * missing.len() as f32) as usize % missing.len()];
            } else {
                chosen = pool[(rng.next_f32() * pool.len() as f32) as usize % pool.len()];
            }
        }
        let dupe = self.owned.contains(chosen.id);
        let scrap = if dupe { RARITY[r].dupe_scrap } else { 0 };
        if dupe {
            self.scrap += scrap;
        } else {
            self.owned.insert(chosen.id.to_string());
        }
        if kind == CrateKind::Std {
            self.pity = if r >= 2 { 0 } else { (self.pity + 1).min(CRATE_PITY_LIMIT) };
        }
        self.opened += 1;
        Some(CrateDrop { item_id: chosen.id.to_string(), rarity: r, dupe, scrap })
    }

    pub fn craft(&mut self, id: &str) -> bool {
        let Some(c) = COSMETICS.iter().find(|c| c.id == id && c.rarity >= 0) else {
            return false;
        };
        if self.owned.contains(id) {
            return false;
        }
        let cost = RARITY[c.rarity as usize].craft_cost;
        if self.scrap < cost {
            return false;
        }
        self.scrap -= cost;
        self.owned.insert(id.to_string());
        true
    }

    pub fn load_from_dir(dir: &Path) -> Self {
        let text = match std::fs::read_to_string(dir.join(SAVE_KEY_LOCKER)) {
            Ok(t) => t,
            Err(_) => return Self::default(),
        };
        serde_json::from_str(&text).unwrap_or_default()
    }

    pub fn save_to_dir(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let text = serde_json::to_string(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(dir.join(SAVE_KEY_LOCKER), text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_xp_and_gold_crates_match_js() {
        assert_eq!(rank_of(1).short, "AB");
        assert_eq!(rank_of(120).name, "General");
        let mut s = LockerSave::default();
        let ups = s.grant_xp(800 + 1000 + 1200 + 1400, Some("kharam.siege"));
        assert_eq!(s.level, 5);
        assert_eq!(ups.last().unwrap().1, CrateKind::Gold);
        assert_eq!(s.crates_std, 3);
        assert_eq!(s.crates_gold, 1);
    }

    #[test]
    fn crate_pity_triggers_epic_or_better() {
        let mut s = LockerSave::default();
        s.crates_std = 1;
        s.pity = CRATE_PITY_LIMIT;
        let mut rng = SeedRng::new(9);
        let drop = s.open_crate(CrateKind::Std, &mut rng).unwrap();
        assert!(drop.rarity >= 2);
        assert_eq!(s.pity, 0);
    }
}
