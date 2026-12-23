//! Zero-dependency GLES 3.0 tactical phosphor-mono 2D HUD & interactive touch controls.
//! Honors `hud_dpr = 1.0` on touch devices (`RenderConfig::hud_dpr`).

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
        if state == GameState::Brief {
            return HudAction::StartPlay;
        }
        if state == GameState::Pause {
            let bw = 240.0_f32;
            let bh = 46.0_f32;
            let bx = (w - bw) * 0.5;
            let by = h * 0.30;
            if (Rect { x: bx, y: by, w: bw, h: bh }).contains(x, y) {
                return HudAction::TogglePause;
            }
            if (Rect { x: bx, y: by + 60.0, w: bw, h: bh }).contains(x, y) {
                return HudAction::CycleFpsCap;
            }
            if (Rect { x: bx, y: by + 120.0, w: bw, h: bh }).contains(x, y) {
                return HudAction::CycleShadowRes;
            }
            if (Rect { x: bx, y: by + 180.0, w: bw, h: bh }).contains(x, y) {
                return HudAction::CycleBloom;
            }
            return HudAction::None;
        }

        if state == GameState::Play {
            let pause_r = Rect { x: w - 84.0, y: 16.0, w: 68.0, h: 42.0 };
            if pause_r.contains(x, y) {
                return HudAction::TogglePause;
            }
            let fire_r = Rect { x: w - 132.0, y: h - 132.0, w: 108.0, h: 108.0 };
            if fire_r.contains(x, y) {
                return HudAction::FireHold;
            }
            let mode_r = Rect { x: 20.0, y: h - 136.0, w: 96.0, h: 44.0 };
            if mode_r.contains(x, y) {
                return HudAction::CycleMode;
            }
            let zoom_r = Rect { x: 20.0, y: h - 80.0, w: 96.0, h: 44.0 };
            if zoom_r.contains(x, y) {
                return HudAction::CycleZoom;
            }
            let rack_w = 72.0_f32;
            let total_w = rack_w * 5.0 + 4.0 * 8.0;
            let rx0 = (w - total_w) * 0.5;
            let ry = h - 56.0;
            for i in 0..5 {
                let r = Rect { x: rx0 + i as f32 * (rack_w + 8.0), y: ry, w: rack_w, h: 40.0 };
                if r.contains(x, y) {
                    return HudAction::SelectWeapon(i);
                }
            }
        }
        HudAction::None
    }

    /// # Safety
    /// Requires a current GLES 3.0 context.
    pub unsafe fn draw(&mut self, gl: &Context, sim: &SimWorld, cfg: &RenderConfig, win_w: f32, win_h: f32) {
        self.verts.clear();
        let (cx, cy) = (win_w * 0.5, win_h * 0.5);

        // Sensor reticle & corner brackets during Play/Brief
        if matches!(sim.state, GameState::Play | GameState::Brief) {
            let g = 18.0;
            let l = 42.0;
            self.fill_rect(cx - g - l, cy - 1.0, l, 2.0, PHOS);
            self.fill_rect(cx + g, cy - 1.0, l, 2.0, PHOS);
            self.fill_rect(cx - 1.0, cy - g - l, 2.0, l, PHOS);
            self.fill_rect(cx - 1.0, cy + g, 2.0, l, PHOS);
            self.stroke_rect(cx - 72.0, cy - 48.0, 144.0, 96.0, 1.5, PHOS_DIM);

            if sim.hit_fx > 0.05 {
                let hc = [RED[0], RED[1], RED[2], sim.hit_fx.min(1.0)];
                self.fill_rect(cx - 10.0, cy - 10.0, 6.0, 2.0, hc);
                self.fill_rect(cx + 4.0, cy - 10.0, 6.0, 2.0, hc);
                self.fill_rect(cx - 10.0, cy + 8.0, 6.0, 2.0, hc);
                self.fill_rect(cx + 4.0, cy + 8.0, 6.0, 2.0, hc);
            }

            // Top telemetry strip
            let mode_s = match sim.mode {
                SensorMode::WhiteHot => "WHOT",
                SensorMode::BlackHot => "BHOT",
                SensorMode::Tv => "TV",
            };
            let zoom_s = format!("{}X", ZOOMS[sim.zoom_idx.min(ZOOMS.len() - 1)] as u32);
            self.draw_text(20.0, 20.0, 2.6, &format!("{}  {}", mode_s, zoom_s), PHOS);
            self.draw_text(20.0, 44.0, 2.2, &format!("SCORE {:06}", sim.score), AMBER);
            self.draw_text(cx - 60.0, 20.0, 2.4, &format!("WAVE {}", sim.waves.wave_n.max(1)), PHOS);
            self.draw_text(win_w - 220.0, 24.0, 2.2, &format!("HULL {}%", sim.integrity.round() as u32), if sim.integrity < 35.0 { RED } else { PHOS });
        }

        match sim.state {
            GameState::Brief => {
                self.fill_rect(0.0, win_h * 0.68, win_w, 96.0, SCRIM);
                self.draw_text(cx - 180.0, win_h * 0.71, 3.6, "SPECTRE OVERWATCH", AMBER);
                self.draw_text(cx - 108.0, win_h * 0.76, 2.4, "TAP TO DEPLOY", PHOS);
            }
            GameState::Play => {
                // Touch buttons
                let pause_r = Rect { x: win_w - 84.0, y: 16.0, w: 68.0, h: 42.0 };
                self.fill_rect(pause_r.x, pause_r.y, pause_r.w, pause_r.h, SCRIM);
                self.stroke_rect(pause_r.x, pause_r.y, pause_r.w, pause_r.h, 1.5, PHOS);
                self.draw_text(pause_r.x + 14.0, pause_r.y + 14.0, 2.0, "II", PHOS);

                let fire_r = Rect { x: win_w - 132.0, y: win_h - 132.0, w: 108.0, h: 108.0 };
                self.fill_rect(fire_r.x, fire_r.y, fire_r.w, fire_r.h, [0.45, 0.08, 0.06, 0.65]);
                self.stroke_rect(fire_r.x, fire_r.y, fire_r.w, fire_r.h, 2.5, RED);
                self.draw_text(fire_r.x + 26.0, fire_r.y + 44.0, 2.8, "FIRE", PHOS);

                let mode_r = Rect { x: 20.0, y: win_h - 136.0, w: 96.0, h: 44.0 };
                self.fill_rect(mode_r.x, mode_r.y, mode_r.w, mode_r.h, SCRIM);
                self.stroke_rect(mode_r.x, mode_r.y, mode_r.w, mode_r.h, 1.5, PHOS);
                self.draw_text(mode_r.x + 16.0, mode_r.y + 14.0, 2.1, "MODE", PHOS);

                let zoom_r = Rect { x: 20.0, y: win_h - 80.0, w: 96.0, h: 44.0 };
                self.fill_rect(zoom_r.x, zoom_r.y, zoom_r.w, zoom_r.h, SCRIM);
                self.stroke_rect(zoom_r.x, zoom_r.y, zoom_r.w, zoom_r.h, 1.5, PHOS);
                self.draw_text(zoom_r.x + 16.0, zoom_r.y + 14.0, 2.1, "ZOOM", PHOS);

                // Weapon rack (slots 0..5)
                let rack_w = 72.0_f32;
                let total_w = rack_w * 5.0 + 4.0 * 8.0;
                let rx0 = (win_w - total_w) * 0.5;
                let ry = win_h - 56.0;
                let ac = &AIRCRAFT[sim.ac_idx.min(AIRCRAFT.len() - 1)];
                for i in 0..5 {
                    let rx = rx0 + i as f32 * (rack_w + 8.0);
                    let active = sim.weapon_idx == i;
                    let w = loadout_weapon(ac, i);
                    self.fill_rect(rx, ry, rack_w, 40.0, SCRIM);
                    self.stroke_rect(rx, ry, rack_w, 40.0, if active { 2.5 } else { 1.0 }, if active { AMBER } else { PHOS_DIM });
                    self.draw_text(rx + 8.0, ry + 13.0, 1.8, w.name, if active { AMBER } else { PHOS });
                }
            }
            GameState::Pause => {
                self.fill_rect(0.0, 0.0, win_w, win_h, SCRIM);
                let bw = 240.0_f32;
                let bh = 46.0_f32;
                let bx = (win_w - bw) * 0.5;
                let by = win_h * 0.30;
                self.draw_text(bx + 62.0, by - 48.0, 3.4, "PAUSED", AMBER);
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
                    let y = by + i as f32 * 60.0;
                    self.fill_rect(bx, y, bw, bh, [0.09, 0.11, 0.10, 0.92]);
                    self.stroke_rect(bx, y, bw, bh, 2.0, if i == 0 { AMBER } else { PHOS });
                    self.draw_text(bx + 24.0, y + 14.0, 2.2, label, PHOS);
                }
            }
            GameState::End => {
                self.fill_rect(0.0, 0.0, win_w, win_h, SCRIM);
                self.draw_text(cx - 120.0, cy - 30.0, 3.4, "SORTIE ENDED", RED);
                self.draw_text(cx - 110.0, cy + 20.0, 2.4, &format!("SCORE {:06}", sim.score), AMBER);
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
