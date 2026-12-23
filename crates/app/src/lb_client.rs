//! Optional remote Supabase/PostgREST leaderboard client (1:1 protocol parity with
//! `index.html:24099-24194`). Zero hardcoded credentials: supply `SPECTRE_LB_URL`,
//! `SPECTRE_LB_KEY`, and optional `SPECTRE_LB_TABLE` (defaults to `scores`) via
//! runtime config or environment variables.

use spectre_sim::leaderboard::{LbMode, LocalLeaderboard, ScoreRow};
#[cfg(feature = "remote-leaderboard")]
use spectre_sim::leaderboard::RawRemoteRow;

#[derive(Debug, Clone)]
pub struct RemoteLbConfig {
    pub url: String,
    pub key: String,
    pub table: String,
}

impl RemoteLbConfig {
    pub fn from_env() -> Option<Self> {
        let url = std::env::var("SPECTRE_LB_URL").ok()?.trim().to_string();
        let key = std::env::var("SPECTRE_LB_KEY").ok()?.trim().to_string();
        if url.is_empty() || key.is_empty() {
            return None;
        }
        let table = std::env::var("SPECTRE_LB_TABLE")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "scores".to_string());
        Some(Self { url, key, table })
    }

    pub fn endpoint(&self, suffix: &str) -> String {
        format!("{}/rest/v1/{}{}", self.url.trim_end_matches('/'), self.table, suffix)
    }

    pub fn needs_bearer(&self) -> bool {
        self.key.starts_with("ey")
    }
}

pub struct LeaderboardClient {
    cfg: Option<RemoteLbConfig>,
    no_level: bool,
}

impl LeaderboardClient {
    pub fn new(cfg: Option<RemoteLbConfig>) -> Self {
        Self { cfg, no_level: false }
    }

    pub fn is_online_configured(&self) -> bool {
        self.cfg.is_some()
    }

    pub fn parse_content_range_rank(header: &str) -> Option<u32> {
        let total = header.split('/').nth(1)?.trim().parse::<u32>().ok()?;
        Some(total + 1)
    }

    #[cfg(feature = "remote-leaderboard")]
    pub fn push_rows(&mut self, rows: &[ScoreRow]) -> bool {
        let Some(cfg) = self.cfg.as_ref() else { return false };
        if rows.is_empty() {
            return false;
        }
        let send = |with_level: bool| -> Result<u16, ureq::Error> {
            let body: Vec<_> = rows.iter().map(|r| r.to_wire(with_level)).collect();
            let mut req = ureq::post(&cfg.endpoint(""))
                .set("apikey", &cfg.key)
                .set("Content-Type", "application/json")
                .set("Prefer", "return=minimal")
                .timeout(std::time::Duration::from_secs(6));
            if cfg.needs_bearer() {
                req = req.set("Authorization", &format!("Bearer {}", cfg.key));
            }
            let resp = req.send_json(body)?;
            Ok(resp.status())
        };

        match send(!self.no_level) {
            Ok(200..=299) => true,
            Err(ureq::Error::Status(400, _)) if !self.no_level => {
                self.no_level = true;
                match send(false) {
                    Ok(200..=299) => true,
                    _ => {
                        self.no_level = false;
                        false
                    }
                }
            }
            _ => false,
        }
    }

    #[cfg(feature = "remote-leaderboard")]
    pub fn flush(&mut self, lb: &mut LocalLeaderboard) -> usize {
        if lb.pending.is_empty() {
            return 0;
        }
        let count = lb.pending.len();
        if self.push_rows(&lb.pending) {
            lb.clear_pending();
            count
        } else {
            0
        }
    }

    #[cfg(feature = "remote-leaderboard")]
    pub fn submit(&mut self, lb: &mut LocalLeaderboard, row: ScoreRow) -> usize {
        let local_rank = lb.record_local(row.clone());
        if self.cfg.is_none() {
            return local_rank;
        }
        if self.push_rows(&lb.pending) {
            lb.clear_pending();
            self.global_rank(&row).map(|r| r as usize).unwrap_or(local_rank)
        } else {
            local_rank
        }
    }

    #[cfg(feature = "remote-leaderboard")]
    pub fn global_rank(&self, row: &ScoreRow) -> Option<u32> {
        let cfg = self.cfg.as_ref()?;
        let url = cfg.endpoint(&format!("?select=score&mode=eq.{}&score=gt.{}", row.m.as_str(), row.s));
        let mut req = ureq::get(&url)
            .set("apikey", &cfg.key)
            .set("Prefer", "count=exact")
            .set("Range", "0-0")
            .timeout(std::time::Duration::from_secs(5));
        if cfg.needs_bearer() {
            req = req.set("Authorization", &format!("Bearer {}", cfg.key));
        }
        let resp = req.call().ok()?;
        let cr = resp.header("content-range")?;
        Self::parse_content_range_rank(cr)
    }

    #[cfg(feature = "remote-leaderboard")]
    pub fn remote_top(&self, mode: Option<LbMode>, limit: usize) -> Option<Vec<ScoreRow>> {
        let cfg = self.cfg.as_ref()?;
        let mut q = format!("?select=*&order=score.desc&limit={}", limit.max(1));
        if let Some(m) = mode {
            q.push_str(&format!("&mode=eq.{}", m.as_str()));
        }
        let mut req = ureq::get(&cfg.endpoint(&q))
            .set("apikey", &cfg.key)
            .timeout(std::time::Duration::from_secs(7));
        if cfg.needs_bearer() {
            req = req.set("Authorization", &format!("Bearer {}", cfg.key));
        }
        let resp = req.call().ok()?;
        let rows: Vec<RawRemoteRow> = resp.into_json().ok()?;
        Some(rows.into_iter().map(ScoreRow::from_raw).collect())
    }

    #[cfg(not(feature = "remote-leaderboard"))]
    pub fn flush(&mut self, _lb: &mut LocalLeaderboard) -> usize { 0 }
    #[cfg(not(feature = "remote-leaderboard"))]
    pub fn submit(&mut self, lb: &mut LocalLeaderboard, row: ScoreRow) -> usize { lb.record_local(row) }
    #[cfg(not(feature = "remote-leaderboard"))]
    pub fn global_rank(&self, _row: &ScoreRow) -> Option<u32> { None }
    #[cfg(not(feature = "remote-leaderboard"))]
    pub fn remote_top(&self, _mode: Option<LbMode>, _limit: usize) -> Option<Vec<ScoreRow>> { None }
}
