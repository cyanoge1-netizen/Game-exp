# Spectre Overwatch — Rust + Android Architecture Spec

This document maps the original WebView game (`assets/index.html`, ~27,300 lines) to the native Rust + Android (`cargo-ndk` + `android-activity` + `glow` OpenGL ES 3.0) workspace in this repository.

## Workspace Layout

- `Cargo.toml` — Workspace root (`resolver = "2"`, `glam 0.29`, `serde 1.0`, `serde_json 1.0`, `log 0.4`).
- `crates/sim/` — Platform-agnostic simulation crate (zero GPU or Android dependencies; runs `cargo test -p spectre-sim` on Linux).
  - `src/constants.rs` — Verbatim constants, airframes (`AIRCRAFT[4]`), maps (`MAPS[6]`), difficulty (`DIFFS[3]`), core weapons (`WEAPONS_CORE[18]`), thermal defaults, sensor/fog/bloom parameters, and save keys.
  - `src/terrain.rs` — 1:1 port of Mulberry32 `SeedRng`, `hash2`, `smoothstep`, `vnoise`, `fbm`, coastline/beach profiles, `ground_h`, `surf_h`, `is_water`, `too_deep`, and crater carving.
  - `src/weapons.rs` — 1:1 port of `MUNITIONS[6]`, `ArmoryConfig`, yield slider math, `make_custom_weapon`, `WeaponState` heat/cooldown/reload/overheat, and unlock checks.
  - `src/leaderboard.rs` — Zero-web leaderboard schema (`LbMode`, `ScoreRow`, `RemoteScorePayload`, `LocalLeaderboard`), sanitization, sorting, and offline queue persisted as JSON files.
  - `src/lib.rs` — `GameState` (`Brief`/`Play`/`Pause`/`End`), `SensorMode` (`WhiteHot`/`BlackHot`/`Tv`), `FpsCap` (`30`/`60`/`Unlimited`), `FramePacer` (pause skip + 15 FPS demo cap + jitter-tolerant pacing), `OrbitState`, `CameraFrame`, and `SimWorld`.
- `crates/app/` — Runtime crate producing `libspectre_app.so` (`cdylib` + `rlib`) and a Linux smoke-check binary (`spectre-app`).
  - `src/shaders/` — GLSL 300 es shaders (`shadow.vert`, `shadow.frag`, `lit.vert`, `lit.frag`, `fsq.vert`, `down.frag`, `blur.frag`, `comp.frag`) with `u_shadowOn` and `u_bloomMode` controls.
  - `src/renderer.rs` — `glow 0.14` OpenGL ES 3.0 renderer with configurable `shadow_res` (`0`/`512`/`1024`/`2048`), `BloomMode` (`Off`/`Half`/`Full`), `render_scale`, no 4× MSAA on mobile, and `hud_dpr = 1.0` on touch.
  - `src/lb_client.rs` — Optional Supabase/PostgREST client (`remote-leaderboard` feature, pure-Rust TLS via `ureq`). Reads `SPECTRE_LB_URL`, `SPECTRE_LB_KEY`, and `SPECTRE_LB_TABLE` from environment (no hardcoded credentials).
  - `src/lib.rs` — Exports `#[no_mangle] pub fn android_main(app: AndroidApp)` for `NativeActivity`, wires EGL ES 3.0, touch drag slew, pause skip, and frame pacing.
  - `src/main.rs` — Minimal Linux host smoke check.
- `rust-android/AndroidManifest.xml` — `android.app.NativeActivity` manifest (`android:hasCode="false"`, `android.app.lib_name = "spectre_app"`).
- `.github/workflows/build-rust-apk.yml` — Runs `cargo check --workspace` and `cargo test -p spectre-sim` on Linux, cross-compiles `libspectre_app.so` (`arm64-v8a`, API 24+) via `cargo-ndk`, packages `.ogg` assets uncompressed (`-0 .ogg`), aligns, signs, and uploads `SpectreOverwatch-rust-arm64-debug.apk`.

## Original `assets/index.html` Line Anchors

Approximate pre-edit anchors in `assets/index.html` (add ~30 lines after the mobile thermal/FPS edits):

| System | Line Range | Port Status |
| --- | --- | --- |
| Shaders (shadow, lit, fsq, down, blur, comp) | `4316–4650` | Ported (`crates/app/src/shaders/`) |
| Render targets & shadow setup | `4651–4715` | Ported (`crates/app/src/renderer.rs`) |
| Procedural noise textures (`detail`, `grain`) | `4717+` | Stubbed (`1×1` placeholder) |
| Maps & palettes | `4783–5088` | Partial (`MAPS[6]` in `constants.rs`) |
| Terrain & craters | `3519–3570`, `5093–5242` | Ported (`crates/sim/src/terrain.rs`) |
| Core weapons | `9204–9932` | Partial (`WEAPONS_CORE[18]` + `weapons.rs`) |
| Airframes | `9933–10032` | Ported (`AIRCRAFT[4]` in `constants.rs`) |
| Wild / randomizers | `10033–10297` | `TODO(port)` |
| Custom Armory | `10298–10470` | Ported (`crates/sim/src/weapons.rs`) |
| SFX & radio audio (`assets/sfx/`, `assets/audio/`) | `10884–10905`, `12068` | `TODO(port)` (assets bundled in APK) |
| Entities (EnemyHelo, Human, Vehicle) | `12171–14093` | `TODO(port)` |
| Projectiles & blasts | `15266`, `20051` | `TODO(port)` |
| `BSTATE` building state texture | `16024–16031` | Stubbed (`128×128` white texture) |
| Structures | `16271` | `TODO(port)` |
| Waves, zombie mode, director, RWR | `17184–18737` | `TODO(port)` |
| Camera / orbit / slew | `18820–19133` | Ported (`crates/sim/src/lib.rs`) |
| Weapon & guided firing update | `19399–19560` | `TODO(port)` |
| Scene render draw calls | `20474–20926` | Stubbed (passes & uniforms wired) |
| Tactical phosphor-mono HUD | `22506–24006` | `TODO(port)` |
| Leaderboard schema & PostgREST protocol | `24007–24220` | Ported (`leaderboard.rs` + `lb_client.rs`) |
| Progression, XP, locker, crates | `25109–25941` | `TODO(port)` |
| Frame loop / pacing | `26885–26941` | Ported (`FramePacer` + `android_main`) |

## Built-In Thermal & FPS Optimizations

1. **Frame pacer**: `30 FPS`, `60 FPS` (default), or `Unlimited` with `1.2ms` jitter tolerance and fixed-step simulation (`SIM_FIXED_DT_SECS`) so physics never runs in slow motion.
2. **Pause skip**: Zero 3D redraws while paused; renders one dirty frame on pause/resize.
3. **Menu demo cap**: `Brief` and `End` states capped at `15 FPS`.
4. **Mobile shadows & bloom**: `shadow_res = 512` default (toggleable `0`/`512`/`1024`/`2048`), `BloomMode::Half` default (`Off`/`Half`/`Full`), no 4× MSAA on mobile, and `hud_dpr = 1.0` on touch.
