//! Library entry point exporting `android_main` into `libspectre_app.so` (cdylib).

pub mod audio;
pub mod hud;
pub mod lb_client;
pub mod meshes;
pub mod renderer;
pub mod textures;

#[cfg(target_os = "android")]
mod android_entry {
    use std::ffi::c_void;
    use std::time::{Duration, Instant};

    use android_activity::input::{InputEvent, MotionAction};
    use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
    use khronos_egl as egl;
    use spectre_sim::constants::ZOOMS;
    use spectre_sim::leaderboard::LocalLeaderboard;
    use spectre_sim::progression::LockerSave;
    use spectre_sim::{FpsCap, GameState, InputState, SimWorld};

    use crate::hud::{HudAction, HudRenderer};
    use crate::lb_client::{LeaderboardClient, RemoteLbConfig};
    use crate::renderer::{BloomMode, RenderConfig, Renderer};

    struct EglState {
        inst: egl::DynamicInstance<egl::EGL1_4>,
        display: egl::Display,
        context: egl::Context,
        surface: egl::Surface,
        width: i32,
        height: i32,
    }

    impl EglState {
        unsafe fn new(native_win: *mut c_void, width: i32, height: i32) -> Result<Self, String> {
            let inst = egl::DynamicInstance::<egl::EGL1_4>::load_required().map_err(|e| e.to_string())?;
            let display = inst.get_display(egl::DEFAULT_DISPLAY).ok_or("no EGL display")?;
            inst.initialize(display).map_err(|e| e.to_string())?;
            let attribs = [
                egl::RED_SIZE, 8,
                egl::GREEN_SIZE, 8,
                egl::BLUE_SIZE, 8,
                egl::ALPHA_SIZE, 8,
                egl::DEPTH_SIZE, 24,
                egl::RENDERABLE_TYPE, egl::OPENGL_ES3_BIT,
                egl::NONE,
            ];
            let config = inst
                .choose_first_config(display, &attribs)
                .map_err(|e| e.to_string())?
                .ok_or("no EGL ES3 config")?;
            let ctx_attribs = [egl::CONTEXT_CLIENT_VERSION, 3, egl::NONE];
            let context = inst
                .create_context(display, config, None, &ctx_attribs)
                .map_err(|e| e.to_string())?;
            let surface = inst
                .create_window_surface(display, config, native_win, None)
                .map_err(|e| e.to_string())?;
            inst.make_current(display, Some(surface), Some(surface), Some(context))
                .map_err(|e| e.to_string())?;
            let _ = inst.swap_interval(display, 0);
            Ok(Self { inst, display, context, surface, width, height })
        }

        fn make_glow(&self) -> glow::Context {
            unsafe {
                glow::Context::from_loader_function(|sym| {
                    self.inst.get_proc_address(sym).map_or(std::ptr::null(), |p| p as *const _)
                })
            }
        }

        fn swap(&self) {
            let _ = self.inst.swap_buffers(self.display, self.surface);
        }

        unsafe fn destroy(self) {
            let _ = self.inst.make_current(self.display, None, None, None);
            let _ = self.inst.destroy_surface(self.display, self.surface);
            let _ = self.inst.destroy_context(self.display, self.context);
            let _ = self.inst.terminate(self.display);
        }
    }

    #[no_mangle]
    pub fn android_main(app: AndroidApp) {
        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(log::LevelFilter::Info)
                .with_tag("SpectreOverwatch"),
        );

        let data_dir = app.internal_data_path();
        let mut sim = SimWorld::new(FpsCap::Fps60);
        let mut lb = data_dir
            .as_ref()
            .map(|p| LocalLeaderboard::load_from_dir(p))
            .unwrap_or_default();
        if let Some(p) = data_dir.as_ref() {
            sim.locker = LockerSave::load_from_dir(p);
        }
        let mut lb_client = LeaderboardClient::new(RemoteLbConfig::from_env());
        if lb_client.is_online_configured() {
            let _ = lb_client.flush(&mut lb);
        }

        let mut egl_state: Option<EglState> = None;
        let mut renderer: Option<Renderer> = None;
        let mut input = InputState { sensitivity: 1.0, ..Default::default() };
        let mut aim_ptr: Option<(i32, f32, f32)> = None;
        let mut fire_ptr: Option<i32> = None;
        let mut last_tick = Instant::now();
        let mut running = true;

        while running {
            let timeout = if sim.state == GameState::Pause {
                Some(Duration::from_millis(33))
            } else {
                Some(Duration::from_millis(1))
            };

            app.poll_events(timeout, |event| match event {
                PollEvent::Main(MainEvent::InitWindow { .. }) => {
                    if let Some(win) = app.native_window() {
                        let w = win.width();
                        let h = win.height();
                        input.viewport_h_px = h as f32;
                        unsafe {
                            match EglState::new(win.ptr().as_ptr() as *mut c_void, w, h) {
                                Ok(es) => {
                                    let cfg = RenderConfig {
                                        shadow_res: 512,
                                        bloom_mode: BloomMode::Half,
                                        render_scale: 1.0,
                                        is_touch: true,
                                    };
                                    match Renderer::new(es.make_glow(), cfg, w, h) {
                                        Ok(r) => {
                                            egl_state = Some(es);
                                            renderer = Some(r);
                                            sim.pacer.on_resize();
                                        }
                                        Err(err) => log::error!("Renderer init failed: {err}"),
                                    }
                                }
                                Err(err) => log::error!("EGL init failed: {err}"),
                            }
                        }
                    }
                }
                PollEvent::Main(MainEvent::TerminateWindow { .. }) => {
                    renderer = None;
                    if let Some(es) = egl_state.take() {
                        unsafe { es.destroy() };
                    }
                }
                PollEvent::Main(MainEvent::WindowResized { .. })
                | PollEvent::Main(MainEvent::ConfigChanged { .. }) => {
                    if let (Some(win), Some(r), Some(es)) = (app.native_window(), renderer.as_mut(), egl_state.as_mut()) {
                        let (w, h) = (win.width(), win.height());
                        es.width = w;
                        es.height = h;
                        input.viewport_h_px = h as f32;
                        unsafe {
                            let _ = r.resize(w, h);
                        }
                        sim.pacer.on_resize();
                    }
                }
                PollEvent::Main(MainEvent::Pause) => {
                    sim.transition(GameState::Pause);
                    if let Some(p) = data_dir.as_ref() {
                        let _ = sim.locker.save_to_dir(p);
                        let _ = lb.save_to_dir(p);
                    }
                }
                PollEvent::Main(MainEvent::Resume { .. }) => {
                    sim.transition(GameState::Play);
                    last_tick = Instant::now();
                }
                PollEvent::Main(MainEvent::Destroy) => {
                    if let Some(p) = data_dir.as_ref() {
                        let _ = sim.locker.save_to_dir(p);
                        let _ = lb.save_to_dir(p);
                    }
                    running = false;
                }
                _ => {}
            });

            if let Ok(mut iter) = app.input_events_iter() {
                while iter.next(|ev| match ev {
                    InputEvent::MotionEvent(me) => {
                        if me.pointer_count() == 0 {
                            return InputStatus::Unhandled;
                        }
                        let (win_w, win_h) = egl_state
                            .as_ref()
                            .map(|es| (es.width as f32, es.height as f32))
                            .unwrap_or((1280.0, 720.0));
                        match me.action() {
                            MotionAction::Down | MotionAction::PointerDown => {
                                let idx = me.pointer_index();
                                let p = me.pointer_at_index(idx);
                                let pid = p.pointer_id();
                                let (px, py) = (p.x(), p.y());
                                match HudRenderer::hit_test(sim.state, px, py, win_w, win_h) {
                                    HudAction::StartPlay => {
                                        sim.transition(GameState::Play);
                                        aim_ptr = None;
                                        fire_ptr = None;
                                        input.firing = false;
                                    }
                                    HudAction::Restart => {
                                        let saved_locker = sim.locker.clone();
                                        let saved_cap = sim.pacer.cap;
                                        sim = SimWorld::new(saved_cap);
                                        sim.locker = saved_locker;
                                        sim.transition(GameState::Play);
                                        aim_ptr = None;
                                        fire_ptr = None;
                                        input.firing = false;
                                    }
                                    HudAction::TogglePause => {
                                        let next = if sim.state == GameState::Pause {
                                            GameState::Play
                                        } else {
                                            GameState::Pause
                                        };
                                        sim.transition(next);
                                        input.firing = false;
                                        fire_ptr = None;
                                        aim_ptr = None;
                                    }
                                    HudAction::FireHold => {
                                        fire_ptr = Some(pid);
                                        input.firing = true;
                                    }
                                    HudAction::CycleMode => {
                                        sim.mode = sim.mode.next();
                                        sim.pacer.on_resize();
                                    }
                                    HudAction::CycleZoom => {
                                        sim.zoom_idx = (sim.zoom_idx + 1) % ZOOMS.len();
                                    }
                                    HudAction::SelectWeapon(widx) => {
                                        sim.weapon_idx = widx;
                                    }
                                    HudAction::CycleFpsCap => {
                                        sim.pacer.cap = match sim.pacer.cap {
                                            FpsCap::Fps30 => FpsCap::Fps60,
                                            FpsCap::Fps60 => FpsCap::Unlimited,
                                            FpsCap::Unlimited => FpsCap::Fps30,
                                        };
                                        sim.pacer.on_resize();
                                    }
                                    HudAction::CycleShadowRes => {
                                        if let (Some(r), Some(es)) = (renderer.as_mut(), egl_state.as_ref()) {
                                            r.cfg.shadow_res = match r.cfg.shadow_res {
                                                0 => 512,
                                                512 => 1024,
                                                1024 => 2048,
                                                _ => 0,
                                            };
                                            unsafe { let _ = r.resize(es.width, es.height); }
                                            sim.pacer.on_resize();
                                        }
                                    }
                                    HudAction::CycleBloom => {
                                        if let (Some(r), Some(es)) = (renderer.as_mut(), egl_state.as_ref()) {
                                            r.cfg.bloom_mode = match r.cfg.bloom_mode {
                                                BloomMode::Off => BloomMode::Half,
                                                BloomMode::Half => BloomMode::Full,
                                                BloomMode::Full => BloomMode::Off,
                                            };
                                            unsafe { let _ = r.resize(es.width, es.height); }
                                            sim.pacer.on_resize();
                                        }
                                    }
                                    HudAction::None => {
                                        if aim_ptr.is_none() {
                                            aim_ptr = Some((pid, px, py));
                                        }
                                    }
                                }
                                InputStatus::Handled
                            }
                            MotionAction::Move => {
                                if let Some((apid, lx, ly)) = aim_ptr {
                                    for i in 0..me.pointer_count() {
                                        let p = me.pointer_at_index(i);
                                        if p.pointer_id() == apid {
                                            let (px, py) = (p.x(), p.y());
                                            let dx = (px - lx).clamp(-120.0, 120.0);
                                            let dy = (py - ly).clamp(-120.0, 120.0);
                                            input.slew_dx_px += dx;
                                            input.slew_dy_px += dy;
                                            aim_ptr = Some((apid, px, py));
                                            break;
                                        }
                                    }
                                }
                                InputStatus::Handled
                            }
                            MotionAction::Up | MotionAction::PointerUp => {
                                let pid = me.pointer_at_index(me.pointer_index()).pointer_id();
                                if fire_ptr == Some(pid) {
                                    fire_ptr = None;
                                    input.firing = false;
                                }
                                if let Some((apid, _, _)) = aim_ptr {
                                    if apid == pid {
                                        aim_ptr = None;
                                    }
                                }
                                InputStatus::Handled
                            }
                            MotionAction::Cancel => {
                                fire_ptr = None;
                                aim_ptr = None;
                                input.firing = false;
                                InputStatus::Handled
                            }
                            _ => InputStatus::Unhandled,
                        }
                    }
                    _ => InputStatus::Unhandled,
                }) {}
            }

            let now = Instant::now();
            let raw_dt = (now - last_tick).as_secs_f32();
            last_tick = now;

            let (should_render, sleep_hint) = sim.pacer.begin_frame(sim.state, raw_dt);
            if should_render {
                let (Some(es), Some(r)) = (egl_state.as_ref(), renderer.as_mut()) else {
                    continue;
                };
                let aspect = es.width.max(1) as f32 / es.height.max(1) as f32;
                let steps = if sim.state == GameState::Pause { 0 } else { sim.pacer.advance_sim(raw_dt) };
                let mut cam = sim.compute_camera(aspect);
                for _ in 0..steps {
                    cam = sim.step(spectre_sim::constants::SIM_FIXED_DT_SECS, &input, aspect);
                    input.slew_dx_px = 0.0;
                    input.slew_dy_px = 0.0;
                }
                unsafe {
                    r.render_frame(&mut sim, &cam);
                }
                es.swap();
            } else if let Some(dur) = sleep_hint {
                std::thread::sleep(dur.min(Duration::from_millis(8)));
            }
        }
    }
}
