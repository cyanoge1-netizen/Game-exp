//! Story mission director, radio callout queue, and combat feed
//! (`assets/index.html:18222-18737` contract).

#[derive(Debug, Clone)]
pub struct RadioLine {
    pub speaker: &'static str,
    pub text: String,
    pub ttl: f32,
}

#[derive(Debug, Clone)]
pub struct FeedEntry {
    pub label: String,
    pub points: u32,
    pub ttl: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryPhase {
    Insert,
    HoldCompound,
    ClearArmor,
    Exfil,
    Complete,
}

impl StoryPhase {
    pub fn objective_text(self) -> &'static str {
        match self {
            Self::Insert => "ESCORT JACKAL INTO COMPOUND",
            Self::HoldCompound => "DEFEND JACKAL — NEUTRALIZE HOSTILES",
            Self::ClearArmor => "DESTROY ENEMY ARMOR & SAM SITES",
            Self::Exfil => "COVER JACKAL EXTRACTION",
            Self::Complete => "MISSION COMPLETE",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Director {
    pub phase: StoryPhase,
    pub phase_t: f32,
    pub radio: Vec<RadioLine>,
    pub feed: Vec<FeedEntry>,
    pub streak: u32,
    pub streak_t: f32,
}

impl Default for Director {
    fn default() -> Self {
        Self {
            phase: StoryPhase::Insert,
            phase_t: 0.0,
            radio: Vec::new(),
            feed: Vec::new(),
            streak: 0,
            streak_t: 0.0,
        }
    }
}

impl Director {
    pub fn say(&mut self, speaker: &'static str, text: impl Into<String>, ttl: f32) {
        if self.radio.len() >= 3 {
            self.radio.remove(0);
        }
        self.radio.push(RadioLine { speaker, text: text.into(), ttl });
    }

    pub fn push_feed(&mut self, label: impl Into<String>, points: u32) {
        if self.feed.len() >= 5 {
            self.feed.remove(0);
        }
        self.feed.push(FeedEntry { label: label.into(), points, ttl: 4.5 });
    }

    pub fn register_kill(&mut self, kills: u32, score_gain: u32) {
        if kills == 0 {
            return;
        }
        self.streak += kills;
        self.streak_t = 5.0;
        let label = if self.streak >= 5 {
            format!("{kills}× EKIA · STREAK {}", self.streak)
        } else if kills > 1 {
            format!("{kills}× EKIA")
        } else {
            "EKIA".to_string()
        };
        self.push_feed(label, score_gain);
    }

    pub fn step(&mut self, dt: f32) {
        self.phase_t += dt;
        if self.streak_t > 0.0 {
            self.streak_t -= dt;
            if self.streak_t <= 0.0 {
                self.streak = 0;
            }
        }
        self.radio.retain_mut(|r| {
            r.ttl -= dt;
            r.ttl > 0.0
        });
        self.feed.retain_mut(|f| {
            f.ttl -= dt;
            f.ttl > 0.0
        });
    }
}
