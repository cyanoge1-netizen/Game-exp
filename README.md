# Spectre Overwatch — Native Rust Android APK

This repository builds **Spectre Overwatch** as a **100% native Rust + OpenGL ES 3.0 Android app** (`NativeActivity` via `cargo-ndk`) with **no WebView**.

## Architecture
- `crates/sim` — Pure Rust game simulation (all 6 maps, destructible buildings, enemies & vehicles, Siege & endless Zombie waves, combat/explosions/SAMs, FX, mission director, ranks/crates/scrap crafting, leaderboard, and Wild/Zombie weapon definitions).
- `crates/app` — Native Android entry point (`android-activity`), OpenGL ES 3.0 renderer (`glow`), procedural textures, GLSL ES 3.0 shaders, multi-part 3D meshes, interactive phosphor-mono 2D touch HUD, pause FPS/shadow/bloom controls, local saves, and `.ogg` SFX manifest.
- `rust-android/AndroidManifest.xml` — NativeActivity manifest (`android:hasCode="false"`, GLES 3.0, zero WebView).

## How to Build the APK on GitHub
1. Push/sync this project to the `main` branch on GitHub.
2. Open the **Actions** tab on GitHub.
3. Wait for (or manually run) **Build Rust ARM64 APK (cargo-ndk)**.
4. Download `SpectreOverwatch-rust-arm64-debug` from **Artifacts** and install the APK on your ARM64 Android device.

## Remaining Optional Enhancements
See `HANDOFF.md` for the checklist (live `.ogg` audio decoder backend, pre-sortie menus, special weapon firing effects, and optional remote leaderboard configuration).
