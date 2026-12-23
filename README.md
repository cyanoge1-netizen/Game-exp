# Spectre Overwatch APK

This repository includes two Android build options on GitHub Actions:

1. **Full Playable Game (Optimized WebView APK)** — Workflow: **Build APK**
   - Contains the complete game, 185 `.ogg` audio clips, global leaderboard, and built-in mobile thermal/FPS optimizations (30 / 60 / Unlimited FPS cap, pause render skip, 15 FPS menu demos, configurable 512/1024/2048/Off shadows, Off/Half/Full bloom, MSAA off on touch, 1× HUD scale on touch, and background timer pause).
2. **Native Rust + Android Starter Port (`cargo-ndk`)** — Workflow: **Build Rust ARM64 APK (cargo-ndk)**
   - Contains the Rust workspace (`Cargo.toml`, `crates/sim`, `crates/app`), ported terrain/armory/leaderboard/camera/frame-pacer core, GLSL ES 3.0 shaders, and Android `NativeActivity` packaging.
   - Note: This is a vertical-slice foundation (not yet all 27k lines of gameplay). See `SPEC.md` and `HANDOFF.md` for the remaining port checklist.

## How to Get the APK on GitHub
1. Push/sync this project to the `main` branch on GitHub.
2. Open the **Actions** tab on GitHub.
3. Click **Build Rust ARM64 APK (cargo-ndk)** (to compile the native Rust starter APK) or **Build APK** (to download the full playable game APK).
4. Download the APK from the **Artifacts** section and install it on your Android device.
