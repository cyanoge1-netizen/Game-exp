//! Zero-dependency GLES 3.0 tactical phosphor-mono 2D HUD & interactive touch controls.
//! Scales all buttons, margins, and typography proportionally from viewport height
//! so controls stay ergonomic across 720p, 1080p, and 1440p Android screens.

use glow::{Buffer, Context, HasContext, NativeProgram, NativeVertexArray};
use spectre_sim::constants::{AIRCRAFT, ZOOMS};
use spectre_sim::ordnance::loadout_weapon;
use spectre_sim::{FpsCap, GameState, SensorMode, SimWorld};

use crate::renderer::{BloomMode, RenderConfig};

const PHOS: [f32; 4] = [0.89, 0.93, 0.89, 0.90];
const PHOS_DIM: [f32; 4] = [0.89, 0.93, 0.89, 0.35];
const AMBER: [f32; 4] = [0.95, 0.66, 0.23, 0.95];
const RED: [f32; 4] = [1.0, 0.29, 0.24, 0.92];
const SCRIM: [f32; 4] = [0.04, 0.05, 0.04, 0.78];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudAction {
    None,
    FireHold,
    CycleMode,
    CycleZoom,
    TogglePause,
    StartPlay,
    Restart,
    SelectWeapon(usize),
    CycleFpsCap,
    CycleShadowRes,
    CycleBloom,
}

#[derive(Debug, Clone, Copy)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

struct HudLayout {
    s: f32,
    pad_x: f32,
    pad_y: f32,
    pause: Rect,
    fire: Rect,
    mode: Rect,
    zoom: Rect,
    rack: [Rect; 5],
    pause_btns: [Rect; 4],
    redeploy: Rect,
}

impl HudLayout {
    fn compute(w: f32, h: f32) -> Self {
        let s = (h / 420.0).clamp(1.0, 3.0);
        let pad_x = 32.0 * s;
        let pad_y = 22.0 * s;

        let pause_w = 56.0 * s;
        let pause_h = 38.0 * s;
        let pause = Rect {
            x: w - pad_x - pause_w,
            y: pad_y,
            w: pause_w,
            h: pause_h,
        };

        let fire_sz = 104.0 * s;
        let fire = Rect {
            x: w - pad_x - fire_sz,
            y: h - pad_y - fire_sz,
            w: fire_sz,
            h: fire_sz,
        };

        let opt_w = 94.0 * s;
        let opt_h = 42.0 * s;
        let opt_gap = 10.0 * s;
        let zoom = Rect {
            x: pad_x,
            y: h - pad_y - opt_h,
            w: opt_w,
            h: opt_h,
        };
        let mode = Rect {
            x: pad_x,
            y: zoom.y - opt_gap - opt_h,
            w: opt_w,
            h: opt_h,
        };

        // Keep weapon rack centered between left optics and right FIRE button.
        let avail_left = mode.x + mode.w + 14.0 * s;
        let avail_right = fire.x - 14.0 * s;
        let avail_w = (avail_right - avail_left).max(200.0);
        let rack_gap = 7.0 * s;
        let rack_w = ((avail_w - rack_gap * 4.0) / 5.0).min(86.0 * s).max(40.0);
        let rack_h = 40.0 * s;
        let total_w = rack_w * 5.0 + rack_gap * 4.0;
        let rx0 = avail_left + (avail_w - total_w) * 0.5;
        let ry = h - pad_y - rack_h;
        let rack = [
            Rect { x: rx0, y: ry, w: rack_w, h: rack_h },
            Rect { x: rx0 + (rack_w + rack_gap), y: ry, w: rack_w, h: rack_h },
            Rect { x: rx0 + 2.0 * (rack_w + rack_gap), y: ry, w: rack_w, h: rack_h },
            Rect { x: rx0 + 3.0 * (rack_w + rack_gap), y: ry, w: rack_w, h: rack_h },
            Rect { x: rx0 + 4.0 * (rack_w + rack_gap), y: ry, w: rack_w, h: rack_h },
        ];

        let bw = (220.0 * s).min(w - pad_x * 2.0);
        let bh = 42.0 * s;
        let bgap = 12.0 * s;
        let bx = (w - bw) * 0.5;
        let by = (h - (bh * 4.0 + bgap * 3.0)) * 0.5 + 14.0 * s;
        let pause_btns = [
            Rect { x: bx, y: by, w: bw, h: bh },
            Rect { x: bx, y: by + (bh + bgap), w: bw, h: bh },
            Rect { x: bx, y: by + 2.0 * (bh + bgap), w: bw, h: bh },
            Rect { x: bx, y: by + 3.0 * (bh + bgap), w: bw, h: bh },
        ];

        let rw = (200.0 * s).min(w - pad_x * 2.0);
        let rh = 46.0 * s;
        let redeploy = Rect {
            x: (w - rw) * 0.5,
            y: h * 0.62,
            w: rw,
            h: rh,
        };

        Self { s, pad_x, pad_y, pause, fire, mode, zoom, rack, pause_btns, redeploy }
    }
}

pub struct HudRenderer {
    prog: NativeProgram,
    vao: NativeVertexArray,
    vbo: Buffer,
    verts: Vec<f32>, // [x, y, r, g, b, a]
}

impl HudRenderer {
    /// # Safety
    /// Requires a current GLES 3.0 context.
    pub unsafe fn new(gl: &Context) -> Result<Self, String> {
        let prog = gl.create_program()?;
        let vs = gl.create_shader(glow::VERTEX_SHADER)?;
        gl.shader_source(vs, include_str!("shaders/hud.vert"));
        gl.compile_shader(vs);
        if !gl.get_shader_compile_status(vs) {
            return Err(format!("HUD VS error: {}", gl.get_shader_info_log(vs)));
        }
        let fs = gl.create_shader(glow::FRAGMENT_SHADER)?;
        gl.shader_source(fs, include_str!("shaders/hud.frag"));
        gl.compile_shader(fs);
        if !gl.get_shader_compile_status(fs) {
            return Err(format!("HUD FS error: {}", gl.get_shader_info_log(fs)));
        }
        gl.attach_shader(prog, vs);
        gl.attach_shader(prog, fs);
        gl.link_program(prog);
        gl.delete_shader(vs);
        gl.delete_shader(fs);
        if !gl.get_program_link_status(prog) {
            return Err(format!("HUD link error: {}", gl.get_program_info_log(prog)));
        }

        let vao = gl.create_vertex_array()?;
        let vbo = gl.create_buffer()?;
        let stride = 6 * std::mem::size_of::<f32>() as i32;
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        gl.buffer_data_size(glow::ARRAY_BUFFER, 0, glow::DYNAMIC_DRAW);
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(1, 4, glow::FLOAT, false, stride, 8);
        gl.bind_vertex_array(None);

        Ok(Self { prog, vao, vbo, verts: Vec::with_capacity(8192) })
    }

    pub fn hit_test(state: GameState, x: f32, y: f32, w: f32, h: f32) -> HudAction {
        let l = HudLayout::compute(w, h);
        match state {
            GameState::Brief => HudAction::StartPlay,
            GameState::End => {
                if l.redeploy.contains(x, y) {
                    HudAction::Restart
                } else {
                    HudAction::None
                }
            }
            GameState::Pause => {
                if l.pause_btns[0].contains(x, y) {
                    HudAction::TogglePause
                } else if l.pause_btns[1].contains(x, y) {
                    HudAction::CycleFpsCap
                } else if l.pause_btns[2].contains(x, y) {
                    HudAction::CycleShadowRes
                } else if l.pause_btns[3].contains(x, y) {
                    HudAction::CycleBloom
                } else {
                    HudAction::None
                }
            }
            GameState::Play => {
                if l.pause.contains(x, y) {
                    return HudAction::TogglePause;
                }
                if l.fire.contains(x, y) {
                    return HudAction::FireHold;
                }
                if l.mode.contains(x, y) {
                    return HudAction::CycleMode;
                }
                if l.zoom.contains(x, y) {
                    return HudAction::CycleZoom;
                }
                for (i, r) in l.rack.iter().enumerate() {
                    if r.contains(x, y) {
                        return HudAction::SelectWeapon(i);
                    }
                }
                HudAction::None
            }
        }
    }

    /// # Safety
    /// Requires a current GLES 3.0 context.
    pub unsafe fn draw(&mut self, gl: &Context, sim: &SimWorld, cfg: &RenderConfig, win_w: f32, win_h: f32) {
        self.verts.clear();
        let l = HudLayout::compute(win_w, win_h);
        let s = l.s;
        let (cx, cy) = (win_w * 0.5, win_h * 0.5);

        // Sensor reticle & corner brackets during Play/Brief
        if matches!(sim.state, GameState::Play | GameState::Brief) {
            let g = 14.0 * s;
            let len = 30.0 * s;
            let th = (1.5 * s).max(2.0);
            self.fill_rect(cx - g - len, cy - th * 0.5, len, th, PHOS);
            self.fill_rect(cx + g, cy - th * 0.5, len, th, PHOS);
            self.fill_rect(cx - th * 0.5, cy - g - len, th, len, PHOS);
            self.fill_rect(cx - th * 0.5, cy + g, th, len, PHOS);
            self.stroke_rect(cx - 56.0 * s, cy - 36.0 * s, 112.0 * s, 72.0 * s, (1.2 * s).max(1.5), PHOS_DIM);

            if sim.hit_fx > 0.05 {
                let hc = [RED[0], RED[1], RED[2], sim.hit_fx.min(1.0)];
                let hs = 6.0 * s;
                let hd = 9.0 * s;
                self.fill_rect(cx - hd, cy - hd, hs, th, hc);
                self.fill_rect(cx + hd - hs, cy - hd, hs, th, hc);
                self.fill_rect(cx - hd, cy + hd - th, hs, th, hc);
                self.fill_rect(cx + hd - hs, cy + hd - th, hs, th, hc);
            }

            // Top telemetry strip (safe-area padded, crisp spacing, zero overlap)
            let mode_s = match sim.mode {
                SensorMode::WhiteHot => "WHOT",
                SensorMode::BlackHot => "BHOT",
                SensorMode::Tv => "TV",
            };
            let zoom_s = format!("{}X", ZOOMS[sim.zoom_idx.min(ZOOMS.len() - 1)] as u32);
            let top_hdr = format!("{}  {}", mode_s, zoom_s);
            let sc_hdr = format!("SCORE {:06}", sim.score);
            let wave_hdr = format!("WAVE {}", sim.waves.wave_n.max(1));
            self.draw_text(l.pad_x, l.pad_y, 1.9 * s, &top_hdr, PHOS);
            self.draw_text(l.pad_x, l.pad_y + 16.0 * s, 1.6 * s, &sc_hdr, AMBER);
            self.draw_text(cx - Self::text_width(&wave_hdr, 1.85 * s) * 0.5, l.pad_y, 1.85 * s, &wave_hdr, PHOS);
            let hull_txt = format!("HULL {}%", sim.integrity.round() as u32);
            let hull_x = l.pause.x - 16.0 * s - Self::text_width(&hull_txt, 1.7 * s);
            self.draw_text(hull_x, l.pad_y + 10.0 * s, 1.7 * s, &hull_txt, if sim.integrity < 35.0 { RED } else { PHOS });
        }

        match sim.state {
            GameState::Brief => {
                let bh = 78.0 * s;
                self.fill_rect(0.0, win_h * 0.64, win_w, bh, SCRIM);
                let title = "SPECTRE OVERWATCH";
                let sub = "TAP TO DEPLOY";
                self.draw_text(cx - Self::text_width(title, 2.8 * s) * 0.5, win_h * 0.64 + 14.0 * s, 2.8 * s, title, AMBER);
                self.draw_text(cx - Self::text_width(sub, 1.9 * s) * 0.5, win_h * 0.64 + 46.0 * s, 1.9 * s, sub, PHOS);
            }
            GameState::Play => {
                // Pause button
                self.fill_rect(l.pause.x, l.pause.y, l.pause.w, l.pause.h, SCRIM);
                self.stroke_rect(l.pause.x, l.pause.y, l.pause.w, l.pause.h, 1.5 * s, PHOS);
                self.draw_text(
                    l.pause.x + (l.pause.w - Self::text_width("II", 1.8 * s)) * 0.5,
                    l.pause.y + (l.pause.h - 9.0 * s) * 0.5,
                    1.8 * s,
                    "II",
                    PHOS,
                );

                // Right-thumb FIRE button
                self.fill_rect(l.fire.x, l.fire.y, l.fire.w, l.fire.h, [0.45, 0.08, 0.06, 0.68]);
                self.stroke_rect(l.fire.x, l.fire.y, l.fire.w, l.fire.h, 2.2 * s, RED);
                self.draw_text(
                    l.fire.x + (l.fire.w - Self::text_width("FIRE", 2.4 * s)) * 0.5,
                    l.fire.y + (l.fire.h - 12.0 * s) * 0.5,
                    2.4 * s,
                    "FIRE",
                    PHOS,
                );

                // Left-thumb optics buttons with live active mode & zoom readout
                let mode_lbl = match sim.mode {
                    SensorMode::WhiteHot => "WHOT",
                    SensorMode::BlackHot => "BHOT",
                    SensorMode::Tv => "TV",
                };
                self.fill_rect(l.mode.x, l.mode.y, l.mode.w, l.mode.h, SCRIM);
                self.stroke_rect(l.mode.x, l.mode.y, l.mode.w, l.mode.h, 1.5 * s, PHOS);
                self.draw_text(
                    l.mode.x + (l.mode.w - Self::text_width(mode_lbl, 1.8 * s)) * 0.5,
                    l.mode.y + (l.mode.h - 9.0 * s) * 0.5,
                    1.8 * s,
                    mode_lbl,
                    AMBER,
                );

                let zoom_lbl = format!("ZOOM {}X", ZOOMS[sim.zoom_idx.min(ZOOMS.len() - 1)] as u32);
                self.fill_rect(l.zoom.x, l.zoom.y, l.zoom.w, l.zoom.h, SCRIM);
                self.stroke_rect(l.zoom.x, l.zoom.y, l.zoom.w, l.zoom.h, 1.5 * s, PHOS);
                self.draw_text(
                    l.zoom.x + (l.zoom.w - Self::text_width(&zoom_lbl, 1.55 * s)) * 0.5,
                    l.zoom.y + (l.zoom.h - 7.8 * s) * 0.5,
                    1.55 * s,
                    &zoom_lbl,
                    PHOS,
                );

                // Centered 5-slot weapon rack
                let ac = &AIRCRAFT[sim.ac_idx.min(AIRCRAFT.len() - 1)];
                for (i, r) in l.rack.iter().enumerate() {
                    let active = sim.weapon_idx == i;
                    let w = loadout_weapon(ac, i);
                    self.fill_rect(r.x, r.y, r.w, r.h, SCRIM);
                    self.stroke_rect(r.x, r.y, r.w, r.h, (if active { 2.2 } else { 1.0 }) * s, if active { AMBER } else { PHOS_DIM });
                    let ts = 1.45 * s;
                    let tw = Self::text_width(w.name, ts);
                    self.draw_text(
                        r.x + ((r.w - tw) * 0.5).max(4.0 * s),
                        r.y + (r.h - 5.0 * ts) * 0.5,
                        ts,
                        w.name,
                        if active { AMBER } else { PHOS },
                    );
                }
            }
            GameState::Pause => {
                self.fill_rect(0.0, 0.0, win_w, win_h, SCRIM);
                let title = "PAUSED";
                self.draw_text(cx - Self::text_width(title, 2.8 * s) * 0.5, l.pause_btns[0].y - 36.0 * s, 2.8 * s, title, AMBER);
                let fps_lbl = match sim.pacer.cap {
                    FpsCap::Fps30 => "FPS: 30",
                    FpsCap::Fps60 => "FPS: 60",
                    FpsCap::Unlimited => "FPS: MAX",
                };
                let sh_lbl = format!("SHADOW: {}", if cfg.shadow_res == 0 { "OFF".to_string() } else { cfg.shadow_res.to_string() });
                let bl_lbl = match cfg.bloom_mode {
                    BloomMode::Off => "BLOOM: OFF",
                    BloomMode::Half => "BLOOM: HALF",
                    BloomMode::Full => "BLOOM: FULL",
                };
                let items = ["RESUME", fps_lbl, sh_lbl.as_str(), bl_lbl];
                for (i, label) in items.iter().enumerate() {
                    let r = l.pause_btns[i];
                    self.fill_rect(r.x, r.y, r.w, r.h, [0.09, 0.11, 0.10, 0.92]);
                    self.stroke_rect(r.x, r.y, r.w, r.h, 1.8 * s, if i == 0 { AMBER } else { PHOS });
                    self.draw_text(
                        r.x + (r.w - Self::text_width(label, 1.8 * s)) * 0.5,
                        r.y + (r.h - 9.0 * s) * 0.5,
                        1.8 * s,
                        label,
                        PHOS,
                    );
                }
            }
            GameState::End => {
                self.fill_rect(0.0, 0.0, win_w, win_h, SCRIM);
                let title = "SORTIE ENDED";
                let sc = format!("SCORE {:06}", sim.score);
                self.draw_text(cx - Self::text_width(title, 2.8 * s) * 0.5, win_h * 0.36, 2.8 * s, title, RED);
                self.draw_text(cx - Self::text_width(&sc, 2.0 * s) * 0.5, win_h * 0.47, 2.0 * s, &sc, AMBER);
                self.fill_rect(l.redeploy.x, l.redeploy.y, l.redeploy.w, l.redeploy.h, [0.09, 0.11, 0.10, 0.94]);
                self.stroke_rect(l.redeploy.x, l.redeploy.y, l.redeploy.w, l.redeploy.h, 2.0 * s, AMBER);
                self.draw_text(
                    l.redeploy.x + (l.redeploy.w - Self::text_width("REDEPLOY", 1.9 * s)) * 0.5,
                    l.redeploy.y + (l.redeploy.h - 9.5 * s) * 0.5,
                    1.9 * s,
                    "REDEPLOY",
                    AMBER,
                );
            }
        }

        if self.verts.is_empty() {
            return;
        }
        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        gl.disable(glow::DEPTH_TEST);
        gl.use_program(Some(self.prog));
        gl.uniform_2_f32(gl.get_uniform_location(self.prog, "u_res").as_ref(), win_w, win_h);
        gl.bind_vertex_array(Some(self.vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo));
        let bytes = std::slice::from_raw_parts(
            self.verts.as_ptr() as *const u8,
            self.verts.len() * std::mem::size_of::<f32>(),
        );
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::DYNAMIC_DRAW);
        gl.draw_arrays(glow::TRIANGLES, 0, (self.verts.len() / 6) as i32);
        gl.bind_vertex_array(None);
        gl.disable(glow::BLEND);
    }

    fn text_width(text: &str, scale: f32) -> f32 {
        (text.chars().count() as f32 * 4.2 * scale).max(0.0)
    }

    fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) {
        let (x1, y1) = (x + w, y + h);
        let pts = [[x, y], [x1, y], [x1, y1], [x, y], [x1, y1], [x, y1]];
        for p in pts {
            self.verts.extend_from_slice(&[p[0], p[1], c[0], c[1], c[2], c[3]]);
        }
    }

    fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32, t: f32, c: [f32; 4]) {
        self.fill_rect(x, y, w, t, c);
        self.fill_rect(x, y + h - t, w, t, c);
        self.fill_rect(x, y, t, h, c);
        self.fill_rect(x + w - t, y, t, h, c);
    }

    fn draw_text(&mut self, x: f32, y: f32, scale: f32, text: &str, c: [f32; 4]) {
        let mut pen_x = x;
        for ch in text.chars() {
            if let Some(rows) = glyph_3x5(ch.to_ascii_uppercase()) {
                for (ry, bits) in rows.iter().enumerate() {
                    for rx in 0..3 {
                        if (bits >> (2 - rx)) & 1 == 1 {
                            self.fill_rect(pen_x + rx as f32 * scale, y + ry as f32 * scale, scale, scale, c);
                        }
                    }
                }
            }
            pen_x += 4.2 * scale;
        }
    }
}

/// Compact zero-dependency 3x5 tactical pixel font.
fn glyph_3x5(ch: char) -> Option<[u8; 5]> {
    Some(match ch {
        'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'G' => [0b111, 0b100, 0b101, 0b101, 0b111],
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'K' => [0b101, 0b110, 0b100, 0b110, 0b101],
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b111, 0b101, 0b101, 0b101, 0b101],
        'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'P' => [0b111, 0b101, 0b111, 0b100, 0b100],
        'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b001, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        ':' => [0b000, 0b010, 0b000, 0b010, 0b000],
        '%' => [0b101, 0b001, 0b010, 0b100, 0b101],
        ' ' => return None,
        _ => return None,
    })
}
