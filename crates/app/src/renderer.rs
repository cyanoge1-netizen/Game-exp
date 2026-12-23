//! Thin OpenGL ES 3.0 renderer built on `glow` (0.14).
//! Thermal / FPS controls wired from day 1:
//! - Configurable `shadow_res` (0 = off, 512 default on mobile, 1024, 2048)
//! - Configurable `bloom_mode` (Off / Half = 3 passes / Full = 6 passes)
//! - Configurable `render_scale` + `hud_dpr = 1.0` on touch
//! Now renders real terrain, town buildings (with live BSTATE collapse), procedural noise textures,
//! and dynamic entities (friendly/enemy troops, vehicles, helicopters, guided rounds).

use glam::Mat4;
use glow::{
    Buffer, Context, HasContext, NativeFramebuffer, NativeProgram, NativeRenderbuffer, NativeTexture,
    NativeVertexArray, PixelUnpackData,
};
use spectre_sim::constants::{
    sun_dir, DEFAULT_SHADOW_RES_MOBILE, FOG_COLOR_THERMAL, FOG_COLOR_TV, FOG_DENSITY_THERMAL,
    FOG_DENSITY_TV, GND_COLOR, HUD_DPR_TOUCH, SKY_COLOR, SUN_COLOR,
};
use spectre_sim::maps::MAPS_FULL;
use spectre_sim::structures::BSTATE_DIM;
use spectre_sim::{CameraFrame, SimWorld};

use crate::hud::HudRenderer;
use crate::meshes::{
    build_buildings_mesh, build_terrain_mesh, push_entity_box, push_helo_mesh, push_human_mesh,
    push_particle_mesh, push_shock_ring, push_tracer_mesh, push_vehicle_mesh, MeshData,
    VERTEX_FLOATS,
};
use crate::textures::{build_detail_rgba, build_grain_rgba, TEX_DIM};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BloomMode {
    Off = 0,
    Half = 1,
    Full = 2,
}

#[derive(Debug, Clone)]
pub struct RenderConfig {
    pub shadow_res: u32,
    pub bloom_mode: BloomMode,
    pub render_scale: f32,
    pub is_touch: bool,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            shadow_res: DEFAULT_SHADOW_RES_MOBILE,
            bloom_mode: BloomMode::Half,
            render_scale: 1.0,
            is_touch: true,
        }
    }
}

impl RenderConfig {
    pub fn hud_dpr(&self, system_dpr: f32) -> f32 {
        if self.is_touch { HUD_DPR_TOUCH } else { system_dpr.min(2.0) }
    }
}

struct ColorTarget {
    fb: NativeFramebuffer,
    tex: NativeTexture,
    depth_rb: Option<NativeRenderbuffer>,
    w: i32,
    h: i32,
}

struct ShadowTarget {
    fb: NativeFramebuffer,
    tex: NativeTexture,
    res: u32,
}

struct GpuMesh {
    vao: NativeVertexArray,
    vbo: Buffer,
    ebo: Buffer,
    index_count: i32,
}

impl GpuMesh {
    unsafe fn new(gl: &Context, usage: u32) -> Result<Self, String> {
        let vao = gl.create_vertex_array()?;
        let vbo = gl.create_buffer()?;
        let ebo = gl.create_buffer()?;
        let stride = (VERTEX_FLOATS * std::mem::size_of::<f32>()) as i32;
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        gl.buffer_data_size(glow::ARRAY_BUFFER, 0, usage);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
        gl.buffer_data_size(glow::ELEMENT_ARRAY_BUFFER, 0, usage);

        // Matches `crates/app/src/shaders/lit.vert` verbatim:
        // loc 0: a_pos (vec3), loc 1: a_nrm (vec3), loc 2: a_col (vec3), loc 3: a_heat (float), loc 4: a_bid (float)
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, stride, 12);
        gl.enable_vertex_attrib_array(2);
        gl.vertex_attrib_pointer_f32(2, 3, glow::FLOAT, false, stride, 24);
        gl.enable_vertex_attrib_array(3);
        gl.vertex_attrib_pointer_f32(3, 1, glow::FLOAT, false, stride, 36);
        gl.enable_vertex_attrib_array(4);
        gl.vertex_attrib_pointer_f32(4, 1, glow::FLOAT, false, stride, 40);
        gl.bind_vertex_array(None);
        Ok(Self { vao, vbo, ebo, index_count: 0 })
    }

    unsafe fn upload(&mut self, gl: &Context, data: &MeshData, usage: u32) {
        gl.bind_vertex_array(Some(self.vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo));
        let v_bytes = std::slice::from_raw_parts(
            data.verts.as_ptr() as *const u8,
            data.verts.len() * std::mem::size_of::<f32>(),
        );
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, v_bytes, usage);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(self.ebo));
        let i_bytes = std::slice::from_raw_parts(
            data.indices.as_ptr() as *const u8,
            data.indices.len() * std::mem::size_of::<u32>(),
        );
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, i_bytes, usage);
        self.index_count = data.indices.len() as i32;
        gl.bind_vertex_array(None);
    }

    unsafe fn draw(&self, gl: &Context) {
        if self.index_count <= 0 {
            return;
        }
        gl.bind_vertex_array(Some(self.vao));
        gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
        gl.bind_vertex_array(None);
    }

    unsafe fn destroy(self, gl: &Context) {
        gl.delete_buffer(self.vbo);
        gl.delete_buffer(self.ebo);
        gl.delete_vertex_array(self.vao);
    }
}

pub struct Renderer {
    gl: Context,
    pub cfg: RenderConfig,
    rt_w: i32,
    rt_h: i32,
    win_w: i32,
    win_h: i32,
    scene: Option<ColorTarget>,
    a1: Option<ColorTarget>,
    a2: Option<ColorTarget>,
    b1: Option<ColorTarget>,
    b2: Option<ColorTarget>,
    shadow: Option<ShadowTarget>,
    lit_prog: NativeProgram,
    shadow_prog: NativeProgram,
    down_prog: NativeProgram,
    blur_prog: NativeProgram,
    comp_prog: NativeProgram,
    fsq_vao: NativeVertexArray,
    detail_tex: NativeTexture,
    grain_tex: NativeTexture,
    bstate_tex: NativeTexture,
    terrain_mesh: GpuMesh,
    buildings_mesh: GpuMesh,
    dynamic_mesh: GpuMesh,
    dynamic_scratch: MeshData,
    hud: HudRenderer,
    uploaded_map_idx: Option<usize>,
}

impl Renderer {
    /// # Safety
    /// Requires a current GLES 3.0 context.
    pub unsafe fn new(gl: Context, cfg: RenderConfig, win_w: i32, win_h: i32) -> Result<Self, String> {
        let lit_prog = compile_program(&gl, include_str!("shaders/lit.vert"), include_str!("shaders/lit.frag"))?;
        let shadow_prog = compile_program(&gl, include_str!("shaders/shadow.vert"), include_str!("shaders/shadow.frag"))?;
        let fsq_vs = include_str!("shaders/fsq.vert");
        let down_prog = compile_program(&gl, fsq_vs, include_str!("shaders/down.frag"))?;
        let blur_prog = compile_program(&gl, fsq_vs, include_str!("shaders/blur.frag"))?;
        let comp_prog = compile_program(&gl, fsq_vs, include_str!("shaders/comp.frag"))?;
        let fsq_vao = gl.create_vertex_array()?;

        // Real 256x256 procedural noise & sensor grain textures from index.html:4780-4820.
        let detail_rgba = build_detail_rgba();
        let detail_tex = make_rgba8_tex(&gl, TEX_DIM, TEX_DIM, &detail_rgba, glow::LINEAR, glow::REPEAT)?;
        let grain_rgba = build_grain_rgba(0x5EED_CAFE);
        let grain_tex = make_rgba8_tex(&gl, TEX_DIM, TEX_DIM, &grain_rgba, glow::NEAREST, glow::REPEAT)?;

        // Live 128x128 BSTATE texture updated whenever buildings collapse.
        let bstate_init = vec![255u8; BSTATE_DIM * BSTATE_DIM * 4];
        let bstate_tex = make_rgba8_tex(
            &gl,
            BSTATE_DIM as i32,
            BSTATE_DIM as i32,
            &bstate_init,
            glow::NEAREST,
            glow::CLAMP_TO_EDGE,
        )?;

        let terrain_mesh = GpuMesh::new(&gl, glow::STATIC_DRAW)?;
        let buildings_mesh = GpuMesh::new(&gl, glow::STATIC_DRAW)?;
        let dynamic_mesh = GpuMesh::new(&gl, glow::DYNAMIC_DRAW)?;
        let hud = HudRenderer::new(&gl)?;

        let mut r = Self {
            gl,
            cfg,
            rt_w: 0,
            rt_h: 0,
            win_w,
            win_h,
            scene: None,
            a1: None,
            a2: None,
            b1: None,
            b2: None,
            shadow: None,
            lit_prog,
            shadow_prog,
            down_prog,
            blur_prog,
            comp_prog,
            fsq_vao,
            detail_tex,
            grain_tex,
            bstate_tex,
            terrain_mesh,
            buildings_mesh,
            dynamic_mesh,
            dynamic_scratch: MeshData::default(),
            hud,
            uploaded_map_idx: None,
        };
        r.resize(win_w, win_h)?;
        Ok(r)
    }

    /// # Safety
    /// Requires a current GLES 3.0 context.
    pub unsafe fn resize(&mut self, win_w: i32, win_h: i32) -> Result<(), String> {
        self.win_w = win_w.max(1);
        self.win_h = win_h.max(1);
        let scale = self.cfg.render_scale.clamp(0.4, 1.0);
        let w = ((self.win_w as f32 * scale) as i32).max(320);
        let h = ((self.win_h as f32 * scale) as i32).max(200);
        self.free_targets();
        self.rt_w = w;
        self.rt_h = h;
        self.scene = Some(make_color_target(&self.gl, w, h, true)?);

        if self.cfg.bloom_mode != BloomMode::Off {
            let aw = (w >> 2).max(1);
            let ah = (h >> 2).max(1);
            self.a1 = Some(make_color_target(&self.gl, aw, ah, false)?);
            self.a2 = Some(make_color_target(&self.gl, aw, ah, false)?);
        }
        if self.cfg.bloom_mode == BloomMode::Full {
            let bw = (w >> 4).max(1);
            let bh = (h >> 4).max(1);
            self.b1 = Some(make_color_target(&self.gl, bw, bh, false)?);
            self.b2 = Some(make_color_target(&self.gl, bw, bh, false)?);
        }
        self.shadow = Some(make_shadow_target(&self.gl, self.cfg.shadow_res)?);
        Ok(())
    }

    unsafe fn sync_world(&mut self, sim: &mut SimWorld) {
        if self.uploaded_map_idx != Some(sim.map_idx) || sim.world_dirty {
            let map = &MAPS_FULL[sim.map_idx.min(MAPS_FULL.len() - 1)];
            let t_mesh = build_terrain_mesh(map, &sim.terrain);
            self.terrain_mesh.upload(&self.gl, &t_mesh, glow::STATIC_DRAW);
            let b_mesh = build_buildings_mesh(&sim.structures);
            self.buildings_mesh.upload(&self.gl, &b_mesh, glow::STATIC_DRAW);
            self.uploaded_map_idx = Some(sim.map_idx);
            sim.world_dirty = false;
        }
        if sim.structures.bstate_dirty {
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.bstate_tex));
            self.gl.tex_sub_image_2d(
                glow::TEXTURE_2D,
                0,
                0,
                0,
                BSTATE_DIM as i32,
                BSTATE_DIM as i32,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                PixelUnpackData::Slice(Some(&sim.structures.bstate_rgba)),
            );
            sim.structures.bstate_dirty = false;
        }

        // Rebuild dynamic multi-part entity meshes + FX particles, tracers, and shockwave rings.
        let dyn_m = &mut self.dynamic_scratch;
        dyn_m.clear();
        for h in &sim.humans {
            if h.alive {
                push_human_mesh(dyn_m, h);
            }
        }
        for v in &sim.vehicles {
            if v.alive {
                push_vehicle_mesh(dyn_m, v);
            }
        }
        for hl in &sim.helos {
            if hl.alive {
                push_helo_mesh(dyn_m, hl, sim.time);
            }
        }
        for m in &sim.guided {
            push_entity_box(dyn_m, m.x, m.y, m.z, 1.2, 1.2, 1.2, [1.0, 0.9, 0.6], 1.5);
        }
        for p in &sim.fx.particles {
            push_particle_mesh(dyn_m, p);
        }
        for t in &sim.fx.tracers {
            push_tracer_mesh(dyn_m, t);
        }
        for ring in &sim.fx.rings {
            push_shock_ring(dyn_m, ring);
        }
        self.dynamic_mesh.upload(&self.gl, &self.dynamic_scratch, glow::DYNAMIC_DRAW);
    }

    /// # Safety
    /// Requires a current GLES 3.0 context.
    pub unsafe fn render_frame(&mut self, sim: &mut SimWorld, cam: &CameraFrame) {
        self.sync_world(sim);

        let gl = &self.gl;
        let thermal = sim.mode.is_thermal();
        let fog_col = if thermal { FOG_COLOR_THERMAL } else { FOG_COLOR_TV };
        let fog_d = if thermal { FOG_DENSITY_THERMAL } else { FOG_DENSITY_TV }
            * (1150.0 / cam.dist.max(1.0)).clamp(0.3, 1.6);
        let sun = sun_dir();
        let svp = Mat4::orthographic_rh_gl(-700.0, 700.0, -700.0, 700.0, 100.0, 2600.0)
            * Mat4::look_at_rh(cam.target + sun * 1000.0, cam.target, glam::Vec3::Y);

        // 1. Optional shadow pass
        if let Some(sh) = &self.shadow {
            if sh.res > 0 {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(sh.fb));
                gl.viewport(0, 0, sh.res as i32, sh.res as i32);
                gl.enable(glow::DEPTH_TEST);
                gl.depth_mask(true);
                gl.clear(glow::DEPTH_BUFFER_BIT);
                gl.use_program(Some(self.shadow_prog));
                let ident = Mat4::IDENTITY;
                gl.uniform_matrix_4_f32_slice(gl.get_uniform_location(self.shadow_prog, "u_vp").as_ref(), false, svp.as_ref());
                gl.uniform_matrix_4_f32_slice(gl.get_uniform_location(self.shadow_prog, "u_model").as_ref(), false, ident.as_ref());
                bind_tex(gl, 2, self.bstate_tex, gl.get_uniform_location(self.shadow_prog, "u_bstate").as_ref());
                self.buildings_mesh.draw(gl);
                self.dynamic_mesh.draw(gl);
            }
        }

        // 2. Main scene pass directly into RT.scene (no 4x MSAA on mobile)
        let Some(scene) = &self.scene else { return };
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(scene.fb));
        gl.viewport(0, 0, self.rt_w, self.rt_h);
        gl.enable(glow::DEPTH_TEST);
        gl.depth_mask(true);
        gl.clear_color(fog_col[0], fog_col[1], fog_col[2], 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        gl.use_program(Some(self.lit_prog));

        let ident = Mat4::IDENTITY;
        let shadow_on = self.cfg.shadow_res > 0;
        let texel = if shadow_on { 1.0 / self.cfg.shadow_res as f32 } else { 1.0 };

        gl.uniform_matrix_4_f32_slice(gl.get_uniform_location(self.lit_prog, "u_vp").as_ref(), false, cam.vp.as_ref());
        gl.uniform_matrix_4_f32_slice(gl.get_uniform_location(self.lit_prog, "u_svp").as_ref(), false, svp.as_ref());
        gl.uniform_matrix_4_f32_slice(gl.get_uniform_location(self.lit_prog, "u_model").as_ref(), false, ident.as_ref());
        gl.uniform_3_f32(gl.get_uniform_location(self.lit_prog, "u_cam").as_ref(), cam.pos.x, cam.pos.y, cam.pos.z);
        gl.uniform_3_f32(gl.get_uniform_location(self.lit_prog, "u_sunDir").as_ref(), sun.x, sun.y, sun.z);
        gl.uniform_3_f32_slice(gl.get_uniform_location(self.lit_prog, "u_sunCol").as_ref(), &SUN_COLOR);
        gl.uniform_3_f32_slice(gl.get_uniform_location(self.lit_prog, "u_skyCol").as_ref(), &SKY_COLOR);
        gl.uniform_3_f32_slice(gl.get_uniform_location(self.lit_prog, "u_gndCol").as_ref(), &GND_COLOR);
        gl.uniform_3_f32_slice(gl.get_uniform_location(self.lit_prog, "u_fogCol").as_ref(), &fog_col);
        gl.uniform_1_f32(gl.get_uniform_location(self.lit_prog, "u_fogD").as_ref(), fog_d);
        gl.uniform_1_f32(gl.get_uniform_location(self.lit_prog, "u_thermal").as_ref(), if thermal { 1.0 } else { 0.0 });
        gl.uniform_1_f32(gl.get_uniform_location(self.lit_prog, "u_heatAdd").as_ref(), 0.0);
        gl.uniform_1_f32(gl.get_uniform_location(self.lit_prog, "u_heatMul").as_ref(), 1.0);
        gl.uniform_1_f32(gl.get_uniform_location(self.lit_prog, "u_char").as_ref(), 0.0);
        gl.uniform_1_f32(gl.get_uniform_location(self.lit_prog, "u_detailAmt").as_ref(), 0.65);
        gl.uniform_1_f32(gl.get_uniform_location(self.lit_prog, "u_wet").as_ref(), 0.0);
        gl.uniform_1_f32(gl.get_uniform_location(self.lit_prog, "u_tag").as_ref(), 0.0);
        gl.uniform_1_i32(gl.get_uniform_location(self.lit_prog, "u_nl").as_ref(), 0);
        gl.uniform_1_f32(gl.get_uniform_location(self.lit_prog, "u_texel").as_ref(), texel);
        gl.uniform_1_f32(gl.get_uniform_location(self.lit_prog, "u_shadowOn").as_ref(), if shadow_on { 1.0 } else { 0.0 });
        bind_tex(gl, 0, self.detail_tex, gl.get_uniform_location(self.lit_prog, "u_detail").as_ref());
        if let Some(sh) = &self.shadow {
            bind_tex(gl, 1, sh.tex, gl.get_uniform_location(self.lit_prog, "u_shadow").as_ref());
        }
        bind_tex(gl, 2, self.bstate_tex, gl.get_uniform_location(self.lit_prog, "u_bstate").as_ref());

        self.terrain_mesh.draw(gl);
        self.buildings_mesh.draw(gl);
        self.dynamic_mesh.draw(gl);

        // 3. Lightweight / toggleable bloom passes
        gl.disable(glow::DEPTH_TEST);
        gl.bind_vertex_array(Some(self.fsq_vao));
        if let (Some(a1), Some(a2)) = (&self.a1, &self.a2) {
            self.fs_pass(self.down_prog, Some(a1), scene.tex, "u_px", (1.0 / self.rt_w as f32, 1.0 / self.rt_h as f32));
            self.fs_pass(self.blur_prog, Some(a2), a1.tex, "u_dir", (1.0 / a1.w as f32, 0.0));
            self.fs_pass(self.blur_prog, Some(a1), a2.tex, "u_dir", (0.0, 1.0 / a1.h as f32));
            if self.cfg.bloom_mode == BloomMode::Full {
                if let (Some(b1), Some(b2)) = (&self.b1, &self.b2) {
                    self.fs_pass(self.down_prog, Some(b1), a1.tex, "u_px", (1.0 / a1.w as f32, 1.0 / a1.h as f32));
                    self.fs_pass(self.blur_prog, Some(b2), b1.tex, "u_dir", (1.0 / b1.w as f32, 0.0));
                    self.fs_pass(self.blur_prog, Some(b1), b2.tex, "u_dir", (0.0, 1.0 / b1.h as f32));
                }
            }
        }

        // 4. Composite thermal/TV post-process to screen
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        gl.viewport(0, 0, self.win_w, self.win_h);
        gl.use_program(Some(self.comp_prog));
        bind_tex(gl, 0, scene.tex, gl.get_uniform_location(self.comp_prog, "u_scene").as_ref());
        let blur_a = self.a1.as_ref().map(|t| t.tex).unwrap_or(scene.tex);
        let blur_b = self.b1.as_ref().map(|t| t.tex).unwrap_or(blur_a);
        bind_tex(gl, 1, blur_a, gl.get_uniform_location(self.comp_prog, "u_blurA").as_ref());
        bind_tex(gl, 2, blur_b, gl.get_uniform_location(self.comp_prog, "u_blurB").as_ref());
        bind_tex(gl, 3, self.grain_tex, gl.get_uniform_location(self.comp_prog, "u_grain").as_ref());
        gl.uniform_1_f32(gl.get_uniform_location(self.comp_prog, "u_mode").as_ref(), sim.mode.as_f32());
        gl.uniform_1_f32(gl.get_uniform_location(self.comp_prog, "u_time").as_ref(), sim.time);
        gl.uniform_1_f32(gl.get_uniform_location(self.comp_prog, "u_flash").as_ref(), sim.flash);
        gl.uniform_1_f32(gl.get_uniform_location(self.comp_prog, "u_hit").as_ref(), sim.hit_fx);
        gl.uniform_1_f32(gl.get_uniform_location(self.comp_prog, "u_static").as_ref(), sim.static_fx * 0.35);
        gl.uniform_1_f32(gl.get_uniform_location(self.comp_prog, "u_grainAmt").as_ref(), 1.0);
        gl.uniform_1_f32(gl.get_uniform_location(self.comp_prog, "u_pal").as_ref(), sim.pal_id as f32);
        gl.uniform_1_f32(gl.get_uniform_location(self.comp_prog, "u_bloomMode").as_ref(), self.cfg.bloom_mode as u8 as f32);
        gl.uniform_4_f32_slice(gl.get_uniform_location(self.comp_prog, "u_foe").as_ref(), &sim.foe_tint);
        gl.uniform_2_f32(gl.get_uniform_location(self.comp_prog, "u_res").as_ref(), self.win_w as f32, self.win_h as f32);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
        gl.bind_vertex_array(None);

        // 5. Render phosphor-mono 2D HUD & touch controls (1.0 DPR on touch)
        self.hud.draw(&self.gl, sim, &self.cfg, self.win_w as f32, self.win_h as f32);
    }

    unsafe fn fs_pass(&self, prog: NativeProgram, dst: Option<&ColorTarget>, src: NativeTexture, u_name: &str, v: (f32, f32)) {
        let gl = &self.gl;
        let (fb, w, h) = match dst {
            Some(t) => (Some(t.fb), t.w, t.h),
            None => (None, self.win_w, self.win_h),
        };
        gl.bind_framebuffer(glow::FRAMEBUFFER, fb);
        gl.viewport(0, 0, w, h);
        gl.use_program(Some(prog));
        bind_tex(gl, 0, src, gl.get_uniform_location(prog, "u_src").as_ref());
        gl.uniform_2_f32(gl.get_uniform_location(prog, u_name).as_ref(), v.0, v.1);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }

    unsafe fn free_targets(&mut self) {
        for t in [self.scene.take(), self.a1.take(), self.a2.take(), self.b1.take(), self.b2.take()].into_iter().flatten() {
            self.gl.delete_texture(t.tex);
            if let Some(rb) = t.depth_rb {
                self.gl.delete_renderbuffer(rb);
            }
            self.gl.delete_framebuffer(t.fb);
        }
        if let Some(s) = self.shadow.take() {
            self.gl.delete_texture(s.tex);
            self.gl.delete_framebuffer(s.fb);
        }
    }
}

unsafe fn bind_tex(gl: &Context, unit: u32, tex: NativeTexture, loc: Option<&glow::UniformLocation>) {
    gl.active_texture(glow::TEXTURE0 + unit);
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.uniform_1_i32(loc, unit as i32);
}

unsafe fn compile_program(gl: &Context, vs_src: &str, fs_src: &str) -> Result<NativeProgram, String> {
    let prog = gl.create_program()?;
    let vs = gl.create_shader(glow::VERTEX_SHADER)?;
    gl.shader_source(vs, vs_src);
    gl.compile_shader(vs);
    if !gl.get_shader_compile_status(vs) {
        return Err(format!("VS compile error: {}", gl.get_shader_info_log(vs)));
    }
    let fs = gl.create_shader(glow::FRAGMENT_SHADER)?;
    gl.shader_source(fs, fs_src);
    gl.compile_shader(fs);
    if !gl.get_shader_compile_status(fs) {
        return Err(format!("FS compile error: {}", gl.get_shader_info_log(fs)));
    }
    gl.attach_shader(prog, vs);
    gl.attach_shader(prog, fs);
    gl.link_program(prog);
    gl.delete_shader(vs);
    gl.delete_shader(fs);
    if !gl.get_program_link_status(prog) {
        return Err(format!("Program link error: {}", gl.get_program_info_log(prog)));
    }
    Ok(prog)
}

unsafe fn make_rgba8_tex(gl: &Context, w: i32, h: i32, pixels: &[u8], filter: u32, wrap: u32) -> Result<NativeTexture, String> {
    let tex = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::RGBA8 as i32,
        w,
        h,
        0,
        glow::RGBA,
        glow::UNSIGNED_BYTE,
        PixelUnpackData::Slice(Some(pixels)),
    );
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, filter as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, filter as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, wrap as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, wrap as i32);
    Ok(tex)
}

unsafe fn make_color_target(gl: &Context, w: i32, h: i32, with_depth: bool) -> Result<ColorTarget, String> {
    let tex = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::RGBA8 as i32,
        w,
        h,
        0,
        glow::RGBA,
        glow::UNSIGNED_BYTE,
        PixelUnpackData::Slice(None),
    );
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
    let fb = gl.create_framebuffer()?;
    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
    gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
    let depth_rb = if with_depth {
        let rb = gl.create_renderbuffer()?;
        gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rb));
        gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT24, w, h);
        gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(rb));
        Some(rb)
    } else {
        None
    };
    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
    Ok(ColorTarget { fb, tex, depth_rb, w, h })
}

unsafe fn make_shadow_target(gl: &Context, res: u32) -> Result<ShadowTarget, String> {
    let alloc = if res > 0 { res } else { 1 };
    let tex = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::DEPTH_COMPONENT24, alloc as i32, alloc as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL as i32);
    let fb = gl.create_framebuffer()?;
    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
    gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(tex), 0);
    gl.draw_buffers(&[glow::NONE]);
    gl.read_buffer(glow::NONE);
    gl.viewport(0, 0, alloc as i32, alloc as i32);
    gl.clear(glow::DEPTH_BUFFER_BIT);
    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
    Ok(ShadowTarget { fb, tex, res })
}
