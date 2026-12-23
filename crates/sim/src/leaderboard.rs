//! 1:1 port of `LB` schema, sanitization, sorting, and offline queue
//! (`index.html:24007-24098`), with zero DOM / `localStorage` dependencies.

use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::constants::{LB_MAX_LOCAL_ROWS, LB_MAX_PENDING_ROWS, SAVE_KEY_PENDING_SCORES, SAVE_KEY_PLAYER_NAME, SAVE_KEY_SCORES};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LbMode {
    Story,
    Siege,
    Zombie,
}

impl LbMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Story => "story",
            Self::Siege => "siege",
            Self::Zombie => "zombie",
        }
    }

    pub fn from_lossy(s: &str) -> Self {
        match s {
            "siege" => Self::Siege,
            "zombie" => Self::Zombie,
            _ => Self::Story,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreRow {
    pub n: String,
    pub s: u32,
    pub m: LbMode,
    pub a: String,
    pub w: u8,
    pub k: u32,
    pub d: u8,
    pub win: bool,
    pub r: u16,
    pub t: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteScorePayload {
    pub name: String,
    pub score: u32,
    pub mode: String,
    pub airframe: String,
    pub progress: u8,
    pub ekia: u32,
    pub diff: u8,
    pub win: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u16>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RawRemoteRow {
    pub n: Option<String>,
    pub name: Option<String>,
    pub s: Option<f64>,
    pub score: Option<f64>,
    pub m: Option<String>,
    pub mode: Option<String>,
    pub a: Option<String>,
    pub airframe: Option<String>,
    pub w: Option<f64>,
    pub progress: Option<f64>,
    pub k: Option<f64>,
    pub ekia: Option<f64>,
    pub d: Option<f64>,
    pub diff: Option<f64>,
    pub win: Option<bool>,
    pub r: Option<f64>,
    pub level: Option<f64>,
    pub t: Option<i64>,
}

impl ScoreRow {
    pub fn clean_initials(input: &str) -> String {
        input
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_uppercase())
            .take(4)
            .collect()
    }

    pub fn clean_airframe(input: &str) -> String {
        input.chars().filter(|c| c.is_ascii_alphanumeric()).take(16).collect()
    }

    pub fn sanitize(mut self) -> Self {
        self.n = Self::clean_initials(&self.n);
        self.s = self.s.min(10_000_000);
        self.a = Self::clean_airframe(&self.a);
        self.w = self.w.min(99);
        self.d = self.d.min(2);
        self.r = self.r.min(999);
        self
    }

    pub fn to_wire(&self, include_level: bool) -> RemoteScorePayload {
        RemoteScorePayload {
            name: self.n.clone(),
            score: self.s,
            mode: self.m.as_str().to_string(),
            airframe: self.a.clone(),
            progress: self.w,
            ekia: self.k,
            diff: self.d,
            win: self.win,
            level: if include_level && self.r > 0 { Some(self.r) } else { None },
        }
    }

    pub fn from_raw(raw: RawRemoteRow) -> Self {
        let score_f = raw.s.or(raw.score).unwrap_or(0.0);
        let score = if score_f.is_finite() && score_f > 0.0 {
            (score_f.round() as u32).min(10_000_000)
        } else {
            0
        };
        let mode_s = raw.m.or(raw.mode).unwrap_or_default();
        ScoreRow {
            n: Self::clean_initials(&raw.n.or(raw.name).unwrap_or_default()),
            s: score,
            m: LbMode::from_lossy(&mode_s),
            a: Self::clean_airframe(&raw.a.or(raw.airframe).unwrap_or_default()),
            w: raw.w.or(raw.progress).unwrap_or(0.0).round().clamp(0.0, 99.0) as u8,
            k: raw.k.or(raw.ekia).unwrap_or(0.0).round().max(0.0) as u32,
            d: raw.d.or(raw.diff).unwrap_or(0.0).round().clamp(0.0, 2.0) as u8,
            win: raw.win.unwrap_or(false),
            r: raw.r.or(raw.level).unwrap_or(0.0).round().clamp(0.0, 999.0) as u16,
            t: raw.t.unwrap_or(0),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct LocalLeaderboard {
    pub player_name: String,
    pub scores: Vec<ScoreRow>,
    pub pending: Vec<ScoreRow>,
}

impl LocalLeaderboard {
    pub fn load_from_dir(dir: &Path) -> Self {
        let scores: Vec<ScoreRow> = read_json(&dir.join(SAVE_KEY_SCORES)).unwrap_or_default();
        let pending: Vec<ScoreRow> = read_json(&dir.join(SAVE_KEY_PENDING_SCORES)).unwrap_or_default();
        let raw_name = std::fs::read_to_string(dir.join(SAVE_KEY_PLAYER_NAME)).unwrap_or_default();
        let mut lb = Self {
            player_name: ScoreRow::clean_initials(&raw_name),
            scores: scores.into_iter().map(ScoreRow::sanitize).collect(),
            pending: pending.into_iter().map(ScoreRow::sanitize).take(LB_MAX_PENDING_ROWS).collect(),
        };
        lb.sort_in_place();
        lb.scores.truncate(LB_MAX_LOCAL_ROWS);
        lb
    }

    pub fn save_to_dir(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        write_json(&dir.join(SAVE_KEY_SCORES), &self.scores)?;
        write_json(&dir.join(SAVE_KEY_PENDING_SCORES), &self.pending)?;
        std::fs::write(dir.join(SAVE_KEY_PLAYER_NAME), self.player_name.as_bytes())?;
        Ok(())
    }

    pub fn set_player_name(&mut self, name: &str) {
        self.player_name = ScoreRow::clean_initials(name);
    }

    pub fn record_local(&mut self, row: ScoreRow) -> usize {
        let row = row.sanitize();
        let marker_t = row.t;
        let marker_s = row.s;
        let marker_n = row.n.clone();

        self.scores.push(row.clone());
        self.sort_in_place();
        self.scores.truncate(LB_MAX_LOCAL_ROWS);

        self.pending.push(row);
        if self.pending.len() > LB_MAX_PENDING_ROWS {
            let overflow = self.pending.len() - LB_MAX_PENDING_ROWS;
            self.pending.drain(0..overflow);
        }

        self.scores
            .iter()
            .position(|e| e.t == marker_t && e.s == marker_s && e.n == marker_n)
            .map(|i| i + 1)
            .unwrap_or(self.scores.len())
    }

    pub fn top(&self, mode: Option<LbMode>, limit: usize) -> Vec<ScoreRow> {
        self.scores
            .iter()
            .filter(|e| mode.map_or(true, |m| e.m == m))
            .take(limit)
            .cloned()
            .collect()
    }

    pub fn clear_pending(&mut self) {
        self.pending.clear();
    }

    fn sort_in_place(&mut self) {
        self.scores.sort_by(|a, b| b.s.cmp(&a.s).then_with(|| a.t.cmp(&b.t)));
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    let text = serde_json::to_string(value)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(path, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_initials_and_sort_match_js() {
        assert_eq!(ScoreRow::clean_initials("ab-12z!"), "AB12");
        let mut lb = LocalLeaderboard::default();
        let r1 = lb.record_local(ScoreRow {
            n: "ace".into(), s: 5000, m: LbMode::Siege, a: "ac130u".into(),
            w: 4, k: 42, d: 1, win: false, r: 3, t: 100,
        });
        let r2 = lb.record_local(ScoreRow {
            n: "brv".into(), s: 9000, m: LbMode::Siege, a: "ac130j".into(),
            w: 7, k: 88, d: 2, win: true, r: 5, t: 200,
        });
        assert_eq!(r1, 1);
        assert_eq!(r2, 1);
        assert_eq!(lb.top(Some(LbMode::Siege), 1)[0].n, "BRV");
        assert_eq!(lb.pending.len(), 2);
    }
}
