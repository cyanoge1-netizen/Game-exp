# Spectre Overwatch Rust Port — Handoff Checklist

This repository currently contains **both**:
1. The **full, playable WebView Android app** (`assets/index.html` + `MainActivity.java` + `.github/workflows/build-apk.yml`) with mobile thermal/FPS optimizations already applied.
2. A **Rust + Android (`cargo-ndk`) vertical-slice workspace** (`Cargo.toml`, `crates/sim`, `crates/app`, `rust-android/`, `.github/workflows/build-rust-apk.yml`) ready to build on GitHub Actions.

> **Important honesty note:** This starter workspace was written in an environment without Rust (`cargo`/`rustc`) or the Android NDK installed. It has **not** yet been compiled locally, and full gameplay (town meshes, enemies, waves, HUD, audio) is intentionally stubbed with `// TODO(port)` markers pointing to exact `assets/index.html` lines.

## First-Run CI Checks (Fix If Needed)

When you run **Build Rust ARM64 APK (cargo-ndk)** on GitHub Actions for the first time, check these APIs if the compiler reports anything:

1. `crates/app/src/lib.rs` — `android-activity = "0.6"`: verify `app.input_events_iter()` loop, `MotionAction`, `me.pointer_at_index(0)` (consider guarding `me.pointer_count() > 0`), and `win.ptr().as_ptr()` passed to `khronos_egl::DynamicInstance::<EGL1_4>::create_window_surface`.
2. `crates/app/src/renderer.rs` — `glow = "0.14"`: verify `PixelUnpackData::Slice(Some(pixels))` / `Slice(None)` and `tex_storage_2d` on GLES 3.0 devices.
3. `crates/app/src/lb_client.rs` — `ureq = "2.12"` (`tls` + `json`): confirm `rustls` cross-compiles cleanly to `aarch64-linux-android` (no OpenSSL dependency). If online sync is undesired, build with `--no-default-features`.
4. **Online leaderboard secrets**: The Supabase URL/key from `assets/index.html:24011` were intentionally **not** hardcoded into Rust. To enable global leaderboard submission in the Rust app, supply `SPECTRE_LB_URL`, `SPECTRE_LB_KEY`, and optionally `SPECTRE_LB_TABLE` at runtime/build time (and move `lb_client.flush(...)` off the main thread once wired to UI).

## Recommended Order to Finish the 1:1 Port

1. **Procedural textures & terrain mesh** (`index.html:4717+`, `5093–5242`, `20614–20639`): generate `detail_tex` and `grain_tex`, build terrain/water/road vertex buffers from `spectre_sim::terrain::Terrain`, and draw them in `Renderer::render_frame`.
2. **Town chunks, structures, and `BSTATE`** (`index.html:16024–16031`, `16271`): generate buildings, upload live `128×128` `bstate_tex`, and hook shadow pass draws (`index.html:20522–20526`).
3. **Weapons, projectiles, guided munitions, and blasts** (`index.html:15266`, `19399–19560`, `20051`): wire `crates/sim/src/weapons.rs` into `SimWorld::step`, add instanced tracers/decals/particles/rings (`index.html:20645–20847`).
4. **Entities, AI, waves, zombie mode, director, RWR** (`index.html:12171–14093`, `17184–18737`).
5. **Tactical phosphor-mono 2D HUD & touch controls** (`index.html:22506–24006`): render reticle, weapon rack, wave status, pause menu (with `fpsCap` / `shadowQ` / `bloomQ` controls), and leaderboard UI at `cfg.hud_dpr(sys_dpr)`.
6. **Audio engine** (`index.html:10884–10905`, `12068`): add `cpal` + `lewton` (or `kira`/`rodio`) behind an `AudioEngine` trait to play the 185 bundled `.ogg` files (`assets/audio/` and `assets/sfx/`).
7. **Progression, XP, locker, and crates** (`index.html:25109–25941`): persist JSON under `app.internal_data_path()` alongside `LocalLeaderboard`.
8. **Optional cleanup**: once the Rust APK reaches feature parity, replace `MainActivity.java` / `assets/index.html` or keep them as a separate branch.
