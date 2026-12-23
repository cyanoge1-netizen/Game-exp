# Native Rust 1:1 Port Plan

Source of truth: private `cyanoge1-netizen/spectre-overwatch-apk` → `assets/index.html`
(27,278 lines, 452 JS functions) and its bundled `assets/*.ogg` audio. The public
repo's `assets/index.html` is only a reference; the shipped game must contain no
WebView, HTML, or JavaScript runtime.

Target: `crates/sim` (platform-independent simulation), `crates/app` (native Android
entry point, OpenGL ES 3 renderer, HUD, audio, persistence). Build/output remains
the signed arm64-v8a debug APK artifact `SpectreOverwatch-rust-arm64-debug`, built in
GitHub Actions.

## Ground Rules

1. Every phase lands as a compiling, tested increment (host `cargo test -p spectre-sim`
   / `cargo check` locally; Android build verified in CI).
2. Port numbers, tables, and behaviour from `assets/index.html` first; refactor only
   after parity tests exist. Keep source line references in comments.
3. The simulation must be deterministic under `SeedRng`/fixed 60 Hz step; render and
   HUD are consumers of sim state, not owners of game rules.
4. No simplified placeholder systems may remain in a "done" phase. A phase is done
   only when the referenced JS functions have Rust equivalents and tests.

## Phase 1 — Simulation Parity

### 1A. Weapon registry, loadouts, and small-arms fire (in progress)
- [x] Audit private tables: `WPN` (index.html:9211-9815), `GUN_CLASS`/`GUNS`/`ARMOURY`
      (9815-9933), `AIRCRAFT` (9933-10033), `EWEAP`/`GUN_MIX`/`pickGun` (12496-12605).
- [x] Full 53-weapon `WPN` registry in Rust (18 airframe + 8 zombie + 27 Armoury),
      lookup by key, and per-airframe 5-slot loadout resolution (replace the old
      `WEAPONS_CORE[weapon_idx]` indexing bug).
- [x] `EWEAP` enemy small-arms table + `pickGun` weighted mix in Rust.
- [x] Enemy/friendly soldier firing loop: advance/engage, band/range checks,
      burst/gap/cooldown cadence, hit chance from distance + difficulty + target
      pose/cover/suppression, tracer + immediate damage application.
- [x] Player `tryFire` core: per-loadout weapon state (mag/reload/heat/overheat),
      AA-target gate (`W.aa`), spread, shell/rocket tracer arcs, missile/bomb guided
      rounds, recoil/shake.
- [x] Wave clear rearm, flare refill, integrity +10, prep timers, `WAVES_TO_WIN=15`.

### 1B. Full projectile, infantry AI, and vehicle combat
- [ ] `enemyAI` maneuver/findFiringPos/cover/retreat/grenade, `friendlyAI` position,
      bound/cover/medic support, and `shootAtAircraft` small-arms return fire.
- [ ] Player shell/rocket enemy-helo intercept and exact airburst timing, `launchArc`
      rockets/grenades/`cookoff`/`smoke` and `updateProjectiles` arcs.
- [ ] `fireTankShell`, `howitzerLogic` salvo, tank/APC/BMP/AAA/AA/howitzer vehicle logic.
- [ ] `updateGuided` refinements (bomb release ballistics, airburst, cluster `bigBlast`).
- [ ] `launchSAM` + `samAI` aim/lock/flee, `updateProjectiles` SAM tracking, flare
      decoys + `popFlares` (key bind / automatic cue).
- [ ] `EnemyHelo` (Mi-24) ingress/attack/rocket/crash/wreck, `shootAtAircraft`, AAA
      tracer fire and damage to airframe.
- [ ] Zombie mode spawn step, `zombieAI` bite/runner/brute, gate staging, `hunt`.
- [ ] Story mission timeline, convoy, insertion, objective/extraction hooks.

### 1C. Modes, waves, scoring, loss and persistence
- [ ] Story / Siege / Zombie selection from menu; mission start/reset (`resetRun`).
- [ ] Openers 1-4, extra rush schedule at 11s/23s, vehicle schedules, SAM schedule,
      Hind schedule, coast sea reinforcement (if maps expose coast).
- [ ] `checkLoss`: squad wiped / compound overrun / aircraft destroyed, end screen summary.
- [ ] Score/kills/feed/banner/objective strings and stats matching JS.
- [ ] Locker/leaderboard/dev-unlock persistence parity (existing modules audited).

### 1D. Special and Wild weapons
- [ ] Wire `WILD_WEAPONS`/`ZEUS_LEVELS` (9) and `ZOMBIE` mystery box tables into firing.
- [ ] `beam`, `arc`, `strike`, `cryo`, `emp`, `swarm`, `gravity`, `singularity`, rail.
- [ ] Mystery box / ground crate flows, custom Armory weapon runtime.

## Phase 2 — World, Collision, Models
- [ ] Map layouts, terrain deformation/craters, structures collapse parity tests.
- [ ] Navigation/block/canSee/raycast parity for AI and reticle.
- [ ] Procedural vehicle/human/helicopter models matching JS `MODELS`/matrix code.

## Phase 3 — Native UI
- [ ] Replace developer HUD with native screens: loading, brief/menu (map, airframe,
      difficulty, mode), pause/settings, message box, gun box, locker, crate,
      dev gate/dev menu, end screen, killcam/sniper overlay.
- [ ] Touch + keyboard/gamepad input, hit testing, animations, accessibility.

## Phase 4 — Renderer and Audio
- [ ] Renderer parity: thermal/TV palettes, bloom/shadows, tracers, particles,
      shock rings, clouds/smoke, HUD reticles, damage/static overlays.
- [ ] Real audio backend for `.ogg` assets: weapon/fire, explosions, SAM/AAA, UI,
      radio chatter, directional attenuation; replace `NullAudio`.

## Phase 5 — Android Build and Verification
- [ ] CI workflow builds signed arm64-v8a debug APK artifact, runs host sim tests.
- [ ] Device/emulator smoke verification of every mode, audio, touch controls.
- [ ] Parity checklist: 53 weapons, 4 airframes, 6 maps, 3 difficulties, 3 modes,
      15-wave siege win, zombie endless, story mission, leaderboard/locker.

## File Map (current)
- `crates/sim/src/constants.rs` — base constants, `WeaponSpec` + 18 airframe weapons,
  `AIRCRAFT`, `MAPS`, `DIFFS`.
- `crates/sim/src/ordnance.rs` (new) — full 53-weapon table, loadout helpers, `WPN` lookup.
- `crates/sim/src/enemy_weapons.rs` (new) — `EWEAP`, `GUN_MIX`, `pick_gun`, enemy fire cadence.
- `crates/sim/src/entities.rs` — `Human`/`Vehicle`/`EnemyHelo` state + AI.
- `crates/sim/src/combat.rs` — detonation, guided rounds, SAMs; expand with arcs/bullets/flares.
- `crates/sim/src/waves.rs` — `WaveDirector` (15-wave siege, zombie spawn, openers).
- `crates/sim/src/lib.rs` — `SimWorld` orchestration, loadout state, `try_fire`, `step`.
- `crates/sim/src/special_weapons.rs` — WILD/ZEUS/zombie tables (wire in 1D).
- `crates/app/src/hud.rs`, `lib.rs` — native UI/input; `audio.rs` — audio backend.
- `crates/app/src/renderer.rs`, `meshes.rs`, `textures.rs` — GLES3 renderer.
