use crate::geometry::{ray_intersect_aabb, SceneGeometry, Vertex};
use crate::model::EntityId;
use crate::solar::SunState;
use crate::terrain::TerrainData;
use glam::{Mat4, Vec3, Vec4};
use glow::HasContext;
use std::mem::size_of;
use zune_jpeg::JpegDecoder;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraState {
    pub target: Vec3,
    pub yaw: f32,      // radians
    pub pitch: f32,    // radians (0.04..1.52)
    pub distance: f32, // meters from target
    pub fov_deg: f32,
}

impl Default for CameraState {
    fn default() -> Self {
        Self::overview_20_acres()
    }
}

impl CameraState {
    pub fn overview_20_acres() -> Self {
        Self {
            target: Vec3::new(10.0, 12.0, 52.0),
            yaw: -0.42,
            pitch: 0.62,
            distance: 230.0,
            fov_deg: 46.0,
        }
    }

    pub fn house_solarium_view(terrain: &TerrainData) -> Self {
        let y = terrain.height_at(27.86, 120.42);
        Self {
            target: Vec3::new(26.0, y + 3.5, 114.0),
            yaw: -2.45,
            pitch: 0.34,
            distance: 34.0,
            fov_deg: 46.0,
        }
    }

    pub fn casper_mountain_sightline(terrain: &TerrainData) -> Self {
        // Eye-level perspective from the solarium looking SW/W toward Casper Mountain!
        let y = terrain.height_at(27.86, 120.42) + 4.2;
        Self {
            target: Vec3::new(-40.0, y + 6.0, 130.0),
            yaw: 1.42,
            pitch: 0.08,
            distance: 72.0,
            fov_deg: 52.0,
        }
    }

    pub fn agrisolar_pool_view(terrain: &TerrainData) -> Self {
        let y = terrain.height_at(66.0, 124.0);
        Self {
            target: Vec3::new(62.0, y + 2.4, 120.0),
            yaw: -0.62,
            pitch: 0.42,
            distance: 42.0,
            fov_deg: 46.0,
        }
    }

    pub fn rabbit_den_cutaway_view(terrain: &TerrainData) -> Self {
        let y = terrain.height_at(-12.4, -22.6);
        Self {
            target: Vec3::new(-12.4, y - 1.2, -22.6),
            yaw: 0.55,
            pitch: 0.52,
            distance: 28.0,
            fov_deg: 46.0,
        }
    }

    pub fn prairie_bunds_view(terrain: &TerrainData) -> Self {
        let y = terrain.height_at(-10.0, 26.0);
        Self {
            target: Vec3::new(-10.0, y + 1.0, 26.0),
            yaw: -0.35,
            pitch: 0.56,
            distance: 155.0,
            fov_deg: 46.0,
        }
    }

    pub fn shop_roundpen_view(terrain: &TerrainData) -> Self {
        // Sweeping view framing 40x60 Shop, 60-ft Geodesic Aquaponic Walipini, NE Rabbit Den & East Roundpen
        let y = terrain.height_at(-14.0, -7.0);
        Self {
            target: Vec3::new(-14.0, y + 2.2, -6.0),
            yaw: 0.42,
            pitch: 0.44,
            distance: 56.0,
            fov_deg: 46.0,
        }
    }

    pub fn focus_zone(x: f32, z: f32, distance: f32, terrain: &TerrainData) -> Self {
        let y = terrain.height_at(x, z);
        Self {
            target: Vec3::new(x, y + 2.0, z),
            yaw: -0.35,
            pitch: 0.68,
            distance,
            fov_deg: 46.0,
        }
    }

    pub fn top_down_plan() -> Self {
        Self {
            target: Vec3::new(4.0, 10.0, 42.0),
            yaw: 0.0,
            pitch: 1.50,
            distance: 360.0,
            fov_deg: 44.0,
        }
    }

    pub fn eye_pos(&self) -> Vec3 {
        let cp = self.pitch.cos();
        let offset = Vec3::new(
            self.distance * cp * self.yaw.sin(),
            self.distance * self.pitch.sin(),
            self.distance * cp * self.yaw.cos(),
        );
        self.target + offset
    }

    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at_rh(self.eye_pos(), self.target, Vec3::Y)
    }

    pub fn proj_matrix(&self, aspect: f32) -> Mat4 {
        Mat4::perspective_rh(self.fov_deg.to_radians(), aspect.max(0.1), 0.5, 22_000.0)
    }

    pub fn orbit(&mut self, dx_px: f32, dy_px: f32) {
        self.yaw -= dx_px * 0.0065;
        self.pitch = (self.pitch + dy_px * 0.0065).clamp(0.04, 1.53);
    }

    pub fn pan(&mut self, dx_px: f32, dy_px: f32) {
        let scale = self.distance * 0.0014;
        let forward = Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos()).normalize();
        let right = Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin()).normalize();
        self.target += (-right * dx_px + forward * dy_px) * scale;
    }

    pub fn zoom(&mut self, delta: f32) {
        let factor = (1.0 + delta * 0.0012).clamp(0.75, 1.35);
        self.distance = (self.distance * factor).clamp(8.0, 1800.0);
    }

    /// Unproject normalized viewport coords (nx, ny in 0..1, top-left origin) into world ray.
    pub fn screen_to_ray(&self, nx: f32, ny: f32, aspect: f32) -> (Vec3, Vec3) {
        let ndc_x = nx * 2.0 - 1.0;
        let ndc_y = 1.0 - ny * 2.0;
        let inv_vp = (self.proj_matrix(aspect) * self.view_matrix()).inverse();
        let near = inv_vp * Vec4::new(ndc_x, ndc_y, -1.0, 1.0);
        let far = inv_vp * Vec4::new(ndc_x, ndc_y, 1.0, 1.0);
        let p_near = near.truncate() / near.w;
        let p_far = far.truncate() / far.w;
        (p_near, (p_far - p_near).normalize())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderSettings {
    pub show_aerial: bool,
    pub show_contours: bool,
    pub cutaway_mode: bool,
    pub shadows_enabled: bool,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            show_aerial: true,
            show_contours: true,
            cutaway_mode: false,
            shadows_enabled: true,
        }
    }
}

const SHADOW_SIZE: i32 = 2048;

const SHADOW_VS: &str = r#"#version 300 es
precision highp float;
layout(location = 0) in vec3 a_pos;
uniform mat4 u_light_vp;
void main() {
    gl_Position = u_light_vp * vec4(a_pos, 1.0);
}
"#;

const SHADOW_FS: &str = r#"#version 300 es
precision highp float;
void main() {}
"#;

const MAIN_VS: &str = r#"#version 300 es
precision highp float;
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec2 a_uv;
layout(location = 3) in vec4 a_color;
layout(location = 4) in float a_flag;

uniform mat4 u_vp;
uniform mat4 u_light_vp;

out vec3 v_world_pos;
out vec3 v_normal;
out vec2 v_uv;
out vec4 v_color;
out float v_flag;
out vec4 v_light_pos;

void main() {
    v_world_pos = a_pos;
    v_normal = a_normal;
    v_uv = a_uv;
    v_color = a_color;
    v_flag = a_flag;
    v_light_pos = u_light_vp * vec4(a_pos, 1.0);
    gl_Position = u_vp * vec4(a_pos, 1.0);
}
"#;

const MAIN_FS: &str = r#"#version 300 es
precision highp float;

in vec3 v_world_pos;
in vec3 v_normal;
in vec2 v_uv;
in vec4 v_color;
in float v_flag;
in vec4 v_light_pos;

uniform sampler2D u_aerial_tex;
uniform sampler2D u_shadow_map;
uniform vec3 u_sun_dir;
uniform vec3 u_sun_color;
uniform vec3 u_sky_color;
uniform vec3 u_ambient;
uniform vec3 u_eye_pos;
uniform float u_show_aerial;
uniform float u_show_contours;
uniform float u_shadows_enabled;

out vec4 frag_color;

float calc_shadow(vec4 light_pos, vec3 n, vec3 l) {
    if (u_shadows_enabled < 0.5) return 1.0;
    vec3 proj = light_pos.xyz / light_pos.w;
    proj = proj * 0.5 + 0.5;
    if (proj.x < 0.01 || proj.x > 0.99 || proj.y < 0.01 || proj.y > 0.99 || proj.z > 1.0) {
        return 1.0;
    }
    float bias = max(0.0022 * (1.0 - dot(n, l)), 0.0006);
    vec2 texel = vec2(1.0 / 2048.0);
    float lit = 0.0;
    for (int x = -1; x <= 1; x++) {
        for (int y = -1; y <= 1; y++) {
            float d = texture(u_shadow_map, proj.xy + vec2(x, y) * texel).r;
            lit += (proj.z - bias <= d) ? 1.0 : 0.0;
        }
    }
    return mix(0.32, 1.0, lit / 9.0);
}

void main() {
    if (v_flag > 4.5) {
        // Unlit overlay (parcel boundary / measurement)
        frag_color = vec4(v_color.rgb, v_color.a);
        return;
    }

    vec3 n = normalize(v_normal);
    vec3 l = normalize(u_sun_dir);
    vec3 v = normalize(u_eye_pos - v_world_pos);
    float ndl = max(dot(n, l), 0.0);

    vec3 albedo = v_color.rgb;
    float alpha = v_color.a;

    // Local USGS 3DEP terrain
    if (v_flag > 0.5 && v_flag < 1.5) {
        vec3 aerial = texture(u_aerial_tex, v_uv).rgb;
        // Hypsometric fallback palette
        float ht = clamp(v_world_pos.y / 30.0, 0.0, 1.0);
        vec3 hypso = mix(vec3(0.35, 0.48, 0.30), vec3(0.66, 0.58, 0.42), ht);
        albedo = mix(hypso, aerial, u_show_aerial) * v_color.rgb;

        // Crisp 5-ft (1.524m) minor & 20-ft (6.096m) major topographic contours!
        if (u_show_contours > 0.5) {
            float y_ft = v_world_pos.y * 3.28084;
            float f5 = abs(fract(y_ft / 5.0 + 0.5) - 0.5) * 5.0;
            float f20 = abs(fract(y_ft / 20.0 + 0.5) - 0.5) * 20.0;
            float minor_line = 1.0 - smoothstep(0.08, 0.24, f5);
            float major_line = 1.0 - smoothstep(0.14, 0.42, f20);
            albedo = mix(albedo, vec3(0.96, 0.89, 0.65), minor_line * 0.28);
            albedo = mix(albedo, vec3(1.0, 0.82, 0.36), major_line * 0.58);
        }
    }

    float shadow = (v_flag > 1.5 && v_flag < 2.5) ? 1.0 : calc_shadow(v_light_pos, n, l);
    // Hemisphere sky/ground ambient + directional sun
    float hemi = n.y * 0.5 + 0.5;
    vec3 ambient = mix(u_ambient * 0.72, u_sky_color * 0.46 + u_ambient * 0.5, hemi);
    vec3 diffuse = u_sun_color * ndl * shadow * 0.92;

    // Specular highlight for glass/water/solar panels
    vec3 spec = vec3(0.0);
    if (v_flag > 2.5 && v_flag < 3.5) {
        vec3 h = normalize(l + v);
        float s = pow(max(dot(n, h), 0.0), 48.0);
        spec = u_sun_color * s * 0.65 * shadow;
        // Fresnel boost for solarium glass & natural pool water
        float fresnel = pow(1.0 - max(dot(n, v), 0.0), 3.0);
        albedo = mix(albedo, u_sky_color, fresnel * 0.35);
    }

    vec3 color = albedo * (ambient + diffuse) + spec;

    // Subterranean / interior slight rim glow for clarity in cutaway mode
    if (v_flag > 3.5 && v_flag < 4.5) {
        color += albedo * 0.16;
    }

    // Distance atmospheric perspective toward Casper Mountain horizon
    float dist = length(u_eye_pos - v_world_pos);
    float fog = 1.0 - exp(-pow(dist / 6200.0, 1.45));
    color = mix(color, u_sky_color * 0.94 + vec3(0.06), clamp(fog, 0.0, 0.82));

    frag_color = vec4(color, alpha);
}
"#;

struct MeshBuffers {
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    ibo: glow::Buffer,
    index_count: i32,
}

pub struct WebGlRenderer {
    gl: glow::Context,
    main_prog: glow::Program,
    shadow_prog: glow::Program,
    aerial_tex: glow::Texture,
    shadow_fbo: glow::Framebuffer,
    shadow_tex: glow::Texture,
    opaque: MeshBuffers,
    transparent: MeshBuffers,
    pub pick_boxes: Vec<crate::geometry::PickBox>,
}

impl WebGlRenderer {
    #[cfg(target_arch = "wasm32")]
    pub fn new(
        gl_ctx: web_sys::WebGl2RenderingContext,
        aerial_jpg_bytes: &[u8],
    ) -> Result<Self, String> {
        let gl = glow::Context::from_webgl2_context(gl_ctx);
        unsafe {
            let main_prog = compile_program(&gl, MAIN_VS, MAIN_FS)?;
            let shadow_prog = compile_program(&gl, SHADOW_VS, SHADOW_FS)?;
            let aerial_tex = upload_aerial_texture(&gl, aerial_jpg_bytes)?;
            let (shadow_fbo, shadow_tex) = create_shadow_target(&gl)?;
            let opaque = create_mesh_buffers(&gl)?;
            let transparent = create_mesh_buffers(&gl)?;

            gl.enable(glow::DEPTH_TEST);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);

            Ok(Self {
                gl,
                main_prog,
                shadow_prog,
                aerial_tex,
                shadow_fbo,
                shadow_tex,
                opaque,
                transparent,
                pick_boxes: Vec::new(),
            })
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn new(
        _gl_ctx: web_sys::WebGl2RenderingContext,
        _aerial_jpg_bytes: &[u8],
    ) -> Result<Self, String> {
        Err("WebGL2 renderer requires wasm32 target".into())
    }

    pub fn upload_scene(&mut self, scene: &SceneGeometry) {
        self.pick_boxes = scene.pick_boxes.clone();
        unsafe {
            upload_mesh(&self.gl, &mut self.opaque, &scene.opaque_verts, &scene.opaque_indices);
            upload_mesh(
                &self.gl,
                &mut self.transparent,
                &scene.transparent_verts,
                &scene.transparent_indices,
            );
        }
    }

    pub fn render(
        &self,
        width: i32,
        height: i32,
        camera: &CameraState,
        sun: &SunState,
        settings: &RenderSettings,
    ) {
        if width <= 0 || height <= 0 {
            return;
        }
        let aspect = width as f32 / height as f32;
        let vp = camera.proj_matrix(aspect) * camera.view_matrix();

        // Directional orthographic shadow frustum covering the 20-acre build zone
        let light_target = Vec3::new(10.0, 12.0, 52.0);
        let light_pos = light_target + sun.direction * 320.0;
        let light_view = Mat4::look_at_rh(light_pos, light_target, Vec3::Y);
        let light_proj = Mat4::orthographic_rh(-240.0, 240.0, -240.0, 240.0, 20.0, 720.0);
        let light_vp = light_proj * light_view;

        unsafe {
            // 1. Shadow depth pass
            if settings.shadows_enabled {
                self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.shadow_fbo));
                self.gl.viewport(0, 0, SHADOW_SIZE, SHADOW_SIZE);
                self.gl.clear(glow::DEPTH_BUFFER_BIT);
                self.gl.color_mask(false, false, false, false);
                self.gl.depth_mask(true);
                self.gl.use_program(Some(self.shadow_prog));
                if let Some(loc) = self.gl.get_uniform_location(self.shadow_prog, "u_light_vp") {
                    self.gl.uniform_matrix_4_f32_slice(Some(&loc), false, &light_vp.to_cols_array());
                }
                self.gl.bind_vertex_array(Some(self.opaque.vao));
                self.gl.draw_elements(glow::TRIANGLES, self.opaque.index_count, glow::UNSIGNED_INT, 0);
                self.gl.color_mask(true, true, true, true);
                self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            }

            // 2. Main viewport pass
            self.gl.viewport(0, 0, width, height);
            self.gl.clear_color(sun.sky_color.x, sun.sky_color.y, sun.sky_color.z, 1.0);
            self.gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            self.gl.use_program(Some(self.main_prog));
            set_mat4(&self.gl, self.main_prog, "u_vp", &vp);
            set_mat4(&self.gl, self.main_prog, "u_light_vp", &light_vp);
            set_vec3(&self.gl, self.main_prog, "u_sun_dir", sun.direction);
            set_vec3(&self.gl, self.main_prog, "u_sun_color", sun.sun_color);
            set_vec3(&self.gl, self.main_prog, "u_sky_color", sun.sky_color);
            set_vec3(&self.gl, self.main_prog, "u_ambient", sun.ambient_color);
            set_vec3(&self.gl, self.main_prog, "u_eye_pos", camera.eye_pos());
            set_f32(&self.gl, self.main_prog, "u_show_aerial", if settings.show_aerial { 1.0 } else { 0.0 });
            set_f32(&self.gl, self.main_prog, "u_show_contours", if settings.show_contours { 1.0 } else { 0.0 });
            set_f32(&self.gl, self.main_prog, "u_shadows_enabled", if settings.shadows_enabled { 1.0 } else { 0.0 });

            self.gl.active_texture(glow::TEXTURE0);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.aerial_tex));
            if let Some(loc) = self.gl.get_uniform_location(self.main_prog, "u_aerial_tex") {
                self.gl.uniform_1_i32(Some(&loc), 0);
            }

            self.gl.active_texture(glow::TEXTURE1);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.shadow_tex));
            if let Some(loc) = self.gl.get_uniform_location(self.main_prog, "u_shadow_map") {
                self.gl.uniform_1_i32(Some(&loc), 1);
            }

            // Opaque geometry
            self.gl.depth_mask(true);
            self.gl.bind_vertex_array(Some(self.opaque.vao));
            self.gl.draw_elements(glow::TRIANGLES, self.opaque.index_count, glow::UNSIGNED_INT, 0);

            // Translucent geometry (glazing, pool water, cutaway terrain)
            self.gl.depth_mask(false);
            self.gl.bind_vertex_array(Some(self.transparent.vao));
            self.gl.draw_elements(glow::TRIANGLES, self.transparent.index_count, glow::UNSIGNED_INT, 0);
            self.gl.depth_mask(true);
            self.gl.bind_vertex_array(None);
        }
    }

    pub fn pick_entity(&self, origin: Vec3, dir: Vec3) -> Option<EntityId> {
        let mut best: Option<(f32, EntityId)> = None;
        for b in &self.pick_boxes {
            if let Some(t) = ray_intersect_aabb(origin, dir, b.min, b.max) {
                if best.map(|(bt, _)| t < bt).unwrap_or(true) {
                    best = Some((t, b.entity));
                }
            }
        }
        best.map(|(_, e)| e)
    }
}

unsafe fn compile_program(gl: &glow::Context, vs_src: &str, fs_src: &str) -> Result<glow::Program, String> {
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
    let prog = gl.create_program()?;
    gl.attach_shader(prog, vs);
    gl.attach_shader(prog, fs);
    gl.link_program(prog);
    if !gl.get_program_link_status(prog) {
        return Err(format!("Program link error: {}", gl.get_program_info_log(prog)));
    }
    gl.delete_shader(vs);
    gl.delete_shader(fs);
    Ok(prog)
}

unsafe fn upload_aerial_texture(
    gl: &glow::Context,
    aerial_jpg_bytes: &[u8],
) -> Result<glow::Texture, String> {
    let mut decoder = JpegDecoder::new(aerial_jpg_bytes);
    let pixels = decoder.decode().map_err(|e| format!("JPEG decode error: {:?}", e))?;
    let info = decoder.info().ok_or("Missing JPEG info")?;

    let tex = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::RGB8 as i32,
        info.width as i32,
        info.height as i32,
        0,
        glow::RGB,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(Some(&pixels)),
    );
    gl.generate_mipmap(glow::TEXTURE_2D);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
    Ok(tex)
}

unsafe fn create_shadow_target(gl: &glow::Context) -> Result<(glow::Framebuffer, glow::Texture), String> {
    let fbo = gl.create_framebuffer()?;
    let tex = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::DEPTH_COMPONENT24 as i32,
        SHADOW_SIZE,
        SHADOW_SIZE,
        0,
        glow::DEPTH_COMPONENT,
        glow::UNSIGNED_INT,
        glow::PixelUnpackData::Slice(None),
    );
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::NEAREST as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);

    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
    gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(tex), 0);
    gl.draw_buffers(&[glow::NONE]);
    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
    Ok((fbo, tex))
}

unsafe fn create_mesh_buffers(gl: &glow::Context) -> Result<MeshBuffers, String> {
    let vao = gl.create_vertex_array()?;
    let vbo = gl.create_buffer()?;
    let ibo = gl.create_buffer()?;

    gl.bind_vertex_array(Some(vao));
    gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
    gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ibo));

    let stride = size_of::<Vertex>() as i32;
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
    gl.enable_vertex_attrib_array(1);
    gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, stride, 12);
    gl.enable_vertex_attrib_array(2);
    gl.vertex_attrib_pointer_f32(2, 2, glow::FLOAT, false, stride, 24);
    gl.enable_vertex_attrib_array(3);
    gl.vertex_attrib_pointer_f32(3, 4, glow::FLOAT, false, stride, 32);
    gl.enable_vertex_attrib_array(4);
    gl.vertex_attrib_pointer_f32(4, 1, glow::FLOAT, false, stride, 48);

    gl.bind_vertex_array(None);
    Ok(MeshBuffers { vao, vbo, ibo, index_count: 0 })
}

unsafe fn upload_mesh(gl: &glow::Context, buf: &mut MeshBuffers, verts: &[Vertex], indices: &[u32]) {
    gl.bind_vertex_array(Some(buf.vao));
    gl.bind_buffer(glow::ARRAY_BUFFER, Some(buf.vbo));
    let vbytes = std::slice::from_raw_parts(verts.as_ptr() as *const u8, verts.len() * size_of::<Vertex>());
    gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, vbytes, glow::DYNAMIC_DRAW);

    gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(buf.ibo));
    let ibytes = std::slice::from_raw_parts(indices.as_ptr() as *const u8, indices.len() * size_of::<u32>());
    gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, ibytes, glow::DYNAMIC_DRAW);
    buf.index_count = indices.len() as i32;
    gl.bind_vertex_array(None);
}

unsafe fn set_mat4(gl: &glow::Context, prog: glow::Program, name: &str, m: &Mat4) {
    if let Some(loc) = gl.get_uniform_location(prog, name) {
        gl.uniform_matrix_4_f32_slice(Some(&loc), false, &m.to_cols_array());
    }
}

unsafe fn set_vec3(gl: &glow::Context, prog: glow::Program, name: &str, v: Vec3) {
    if let Some(loc) = gl.get_uniform_location(prog, name) {
        gl.uniform_3_f32(Some(&loc), v.x, v.y, v.z);
    }
}

unsafe fn set_f32(gl: &glow::Context, prog: glow::Program, name: &str, v: f32) {
    if let Some(loc) = gl.get_uniform_location(prog, name) {
        gl.uniform_1_f32(Some(&loc), v);
    }
}
