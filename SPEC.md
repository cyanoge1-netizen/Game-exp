# Spectre Overwatch — Rust + Android Architecture Spec

Native Rust + Android (`cargo-ndk` + `android-activity` + `glow` OpenGL ES 3.0) workspace ported systematically from `assets/index.html` (Spectre Overwatch v1.2).

## `crates/sim/` — Platform-Agnostic Simulation (Zero GPU / Android Deps)

| Module | Contents |
| --- | --- |
| `src/constants.rs` | Thermal defaults, world/orbit/fog/bloom constants, `DIFFS[3]`, `MAPS[6]`, `WEAPONS_CORE[18]`, `AIRCRAFT[4]`, save keys |
| `src/special_weapons.rs` | `ZEUS_LEVELS[5]`, all 9 `WILD_WEAPONS`, 8 `ZOMBIE_STARTERS`, and 27 `MYSTERY_BOX_GUNS` |
| `src/maps.rs` | All 6 `MAPS_FULL` layouts, all 6 `PALETTES`, `WIND`, and deterministic `generate_lots()` |
| `src/terrain.rs` | Mulberry32 `SeedRng`, `hash2`, `vnoise`, `fbm`, coast/beach profiles, `ground_h`, `surf_h`, crater carving |
| `src/structures.rs` | Live `BSTATE` (`128×128` RGBA8), damage tiers, collapse physics, and radial splash queries |
| `src/entities.rs` | `Human`, `Vehicle` (armor tiers), `EnemyHelo` (Hind), zombie variants, movement/melee AI |
| `src/waves.rs` | `WaveDirector` for Siege (12-wave victory, vehicles, Hind, SAMs) and Zombie (endless, `zombie_mix`) |
| `src/combat.rs` | `GuidedRound`, `EnemySam`, `BlastWave`, crater creation, splash damage, laser guidance |
| `src/fx.rs` | Bounded mobile `FxWorld` (`Particle`, `TracerStreak`, `ShockRing`) |
| `src/director.rs` | `StoryPhase` objective machine, radio callouts, kill-streak tracker, and combat feed |
| `src/weapons.rs` | `MUNITIONS[6]`, Custom Armory yield slider math, `make_custom_weapon`, `WeaponState`, unlock checks |
| `src/progression.rs` | `RANKS[19]`, `RARITY[5]`, `COSMETICS`, XP/leveling, supply/gold crates with pity, scrap crafting, `ac130.locker.v1` JSON save |
| `src/leaderboard.rs` | Zero-web `LbMode`, `ScoreRow`, sanitization, sorting, offline queue (`ac130.scores.v1`, `ac130.pending.v1`) |
| `src/lib.rs` | `GameState`, `SensorMode`, `FpsCap`, `FramePacer` (pause skip + 15 FPS demo cap + jitter tolerance), `OrbitState`, wired `SimWorld` |

## `crates/app/` — Runtime, GLES 3.0 Renderer, HUD, Audio & Networking

| Module | Contents |
| --- | --- |
| `src/shaders/` | 10 GLSL 300 es shaders (`shadow`, `lit`, `fsq`, `down`, `blur`, `comp`, `hud`) |
| `src/textures.rs` | Procedural 256×256 FBM `detail` and `grain` textures |
| `src/meshes.rs` | Terrain, `BSTATE`-linked town buildings, multi-part humans/vehicles/Hind rotorcraft, particles, tracers, shockwave rings |
| `src/renderer.rs` | `glow 0.14` ES 3.0 pipeline: optional shadow pass (`u_vp`), direct scene target (no 4× MSAA on mobile), live `BSTATE` upload, toggleable bloom (`Off`/`Half`/`Full`), thermal/TV post-process, 2D HUD pass |
| `src/hud.rs` | Zero-dependency GLES 3.0 phosphor-mono 2D HUD, 3×5 bitmap font, reticle, hit marker, telemetry strip, touch buttons (`FIRE`, `MODE`, `ZOOM`, `WPN 1-5`, `PAUSE`), and pause menu (`FPS`, `SHADOW`, `BLOOM`, `RESUME`) |
| `src/audio.rs` | `AudioEngine` trait + verbatim `.ogg` `SFX_MANIFEST` (20 groups pointing to `assets/sfx/*.ogg`) + `NullAudio` stub |
| `src/lb_client.rs` | Optional Supabase/PostgREST client (`remote-leaderboard`, pure-Rust `ureq` + `rustls`, env-configured) |
| `src/lib.rs` | `#[no_mangle] pub fn android_main` wiring EGL ES 3.0, touch controls, drag slew, pause/destroy saves, and frame pacing |
| `src/main.rs` | Linux host smoke-check binary |

## Thermal & FPS Policy

- **Frame pacer**: `30 FPS`, `60 FPS` (default), or `MAX` with `1.2ms` jitter tolerance and fixed-step physics (`1/60s`).
- **Pause skip**: Zero 3D redraws while paused (one dirty frame on pause/resize/settings change).
- **Menu demo cap**: `Brief` / `End` states capped at `15 FPS`.
- **Mobile GPU savings**: `shadow_res = 512` default (`0`/`512`/`1024`/`2048`), `BloomMode::Half` default (`Off`/`Half`/`Full`), MSAA disabled on mobile, bounded FX pools, `hud_dpr = 1.0` on touch.
