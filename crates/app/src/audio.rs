//! Thin audio engine trait + verbatim SFX manifest pointing to the bundled `.ogg`
//! assets under `assets/sfx/` and `assets/audio/` (`assets/index.html:10947+`).
//! Wire `cpal` + `lewton` (or `kira`/`rodio`) behind `AudioEngine` for full playback.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SfxEvent {
    Gun25mm,
    Gun40mm,
    Gun105mm,
    GunMini,
    GunVulcan,
    OrdRocket,
    OrdMissile,
    OrdStrike,
    BoomSm,
    BoomMd,
    BoomLg,
    MegaBoom,
    NukeBoom,
    Collapse,
    Flares,
    HullHit,
    AaaBurst,
    Reload105,
    ReloadSm,
    Thud,
}

impl SfxEvent {
    pub fn ogg_variants(self) -> &'static [&'static str] {
        match self {
            Self::Gun25mm => &["sfx/gun_25mm_01.ogg", "sfx/gun_25mm_02.ogg", "sfx/gun_25mm_03.ogg"],
            Self::Gun40mm => &["sfx/gun_40mm_01.ogg", "sfx/gun_40mm_02.ogg", "sfx/gun_40mm_03.ogg"],
            Self::Gun105mm => &["sfx/gun_105mm_01.ogg", "sfx/gun_105mm_02.ogg"],
            Self::GunMini => &["sfx/gun_mini_01.ogg", "sfx/gun_mini_02.ogg"],
            Self::GunVulcan => &["sfx/gun_vulcan_01.ogg"],
            Self::OrdRocket => &["sfx/ord_rocket_01.ogg", "sfx/ord_rocket_02.ogg"],
            Self::OrdMissile => &["sfx/ord_missile_01.ogg", "sfx/ord_missile_02.ogg"],
            Self::OrdStrike => &["sfx/ord_strike_01.ogg"],
            Self::BoomSm => &["sfx/boom_sm_01.ogg", "sfx/boom_sm_02.ogg", "sfx/boom_sm_03.ogg"],
            Self::BoomMd => &["sfx/boom_md_01.ogg", "sfx/boom_md_02.ogg", "sfx/boom_md_03.ogg"],
            Self::BoomLg => &["sfx/boom_lg_01.ogg", "sfx/boom_lg_02.ogg", "sfx/boom_lg_03.ogg"],
            Self::MegaBoom => &["sfx/mega_boom_01.ogg"],
            Self::NukeBoom => &["sfx/nuke_boom_01.ogg"],
            Self::Collapse => &["sfx/collapse_01.ogg", "sfx/collapse_02.ogg"],
            Self::Flares => &["sfx/flares_01.ogg"],
            Self::HullHit => &["sfx/hull_hit_01.ogg", "sfx/hull_hit_02.ogg"],
            Self::AaaBurst => &["sfx/aaa_burst_01.ogg", "sfx/aaa_burst_02.ogg"],
            Self::Reload105 => &["sfx/reload_105_01.ogg"],
            Self::ReloadSm => &["sfx/reload_sm_01.ogg"],
            Self::Thud => &["sfx/thud_01.ogg", "sfx/thud_02.ogg"],
        }
    }
}

pub trait AudioEngine {
    fn play_sfx(&mut self, event: SfxEvent, gain: f32, distance_m: f32);
    fn play_radio(&mut self, clip_name: &str);
    fn set_muted(&mut self, muted: bool);
}

/// Safe no-op backend until `cpal` + `lewton` decoding is enabled on Android CI.
#[derive(Default)]
pub struct NullAudio;

impl AudioEngine for NullAudio {
    fn play_sfx(&mut self, _event: SfxEvent, _gain: f32, _distance_m: f32) {}
    fn play_radio(&mut self, _clip_name: &str) {}
    fn set_muted(&mut self, _muted: bool) {}
}
