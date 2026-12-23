# Spectre Overwatch Rust Port — Handoff Checklist

All core simulation modules, procedural textures, GLSL ES 3.0 shaders, multi-part 3D unit/vehicle/rotorcraft meshes, bounded FX (particles, tracers, shockwave rings), interactive phosphor-mono 2D HUD + touch controls, pause thermal/FPS settings menu, persistent locker/leaderboard saves, Wild/Zombie weapon tables, Story director, and `.ogg` SFX manifest are in the Rust workspace (`crates/sim` + `crates/app`).

> **Note:** This environment has no `cargo`/`rustc` or Android NDK installed, so compilation and unit tests run on GitHub Actions (**Build Rust ARM64 APK (cargo-ndk)**).

## First-Run CI Checks

1. `crates/app/src/lib.rs` — confirm `android-activity 0.6` input iterator & `khronos-egl 6.0` `create_window_surface` signatures on `aarch64-linux-android`.
2. `crates/app/src/renderer.rs` — confirm `glow 0.14` `PixelUnpackData::Slice(...)` and GLES 3.0 `tex_storage_2d`.
3. `crates/app/src/lb_client.rs` — confirm `ureq 2.12` (`rustls`) cross-compiles cleanly (or pass `--no-default-features` to disable online sync). Set `SPECTRE_LB_URL` / `SPECTRE_LB_KEY` / `SPECTRE_LB_TABLE` to enable remote leaderboard sync.

## Remaining Enhancements Beyond First Playable Native APK

1. **Live `.ogg` playback backend**: wire `cpal` + `lewton` (or `kira`/`rodio`) behind `crates/app/src/audio.rs::AudioEngine` to decode and play the 185 bundled `.ogg` clips in `assets/sfx/` and `assets/audio/`.
2. **Pre-sortie UI screens**: map selector (all 6 maps), airframe selector (AC-130U/J, AH-64E, MQ-9), difficulty, Custom Armory yield sliders, crate-opening screen, and leaderboard view rendered in `crates/app/src/hud.rs`.
3. **Gameplay depth polish**: wire `special_weapons.rs` (Zeus beam, railgun, arc chain, singularity, cryo, EMP, swarm, inverter) and `weapons.rs` (Custom Armory) directly into `SimWorld::try_fire` weapon rack slots, plus flare countermeasures and building rubble skirts.
4. **Full WebView fallback**: `.github/workflows/build-apk.yml` remains intact so the original optimized WebView game is also always buildable.
