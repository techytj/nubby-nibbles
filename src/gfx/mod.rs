//! The 3D look: a small renderer over miniquad, sitting beside macroquad's 2D drawing.
//!
//! A frame is a `Scene` (camera, lights, sculpted pieces, sprites). It's drawn in HDR:
//! the mirror image for the polished floor, the scene itself, then bloom and the final
//! grade, and the finished picture is handed to macroquad to put on screen, with the
//! score and menus on top. `portrait` draws a character into a corner of a shared
//! sheet instead, for menus, lives and anywhere else a character sits on flat art.
//!
//! The game's rules know nothing of any of this.

pub mod chars;
pub mod mesh;
pub mod shaders;
pub mod play;
pub mod show;
pub mod tricks;
pub mod world;

use macroquad::miniquad::*;
use macroquad::prelude::{get_time, vec2, vec3, Mat4, Rect, Vec2, Vec3};
use mesh::Builder;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quality {
    /// software graphics: no reflections or shadows, drawn smaller
    Lite,
    /// TV boxes: tuned to hold 60 FPS on the Shield
    Tv,
    /// TV boxes and modest graphics chips
    High,
    /// everything on
    Ultra,
}

impl Quality {
    pub fn name(self) -> &'static str {
        ["LITE", "TV", "HIGH", "ULTRA"][self as usize]
    }
    fn header(self) -> String {
        let (lights, steps, refl, fxaa) = match self {
            Quality::Lite => (3, 0, 0, 0),
            Quality::Tv => (4, 3, 1, 1),
            Quality::High => (6, 7, 1, 1),
            Quality::Ultra => (8, 14, 2, 0),
        };
        format!("#define LIGHTS {lights}\n#define SHADOW_STEPS {steps}\n#define REFLECT {refl}\n#define FXAA {fxaa}\n")
    }
    /// How many of the lights throw real shadows.
    fn shadows(self) -> f32 {
        [0.0, 1.0, 1.0, 5.0][self as usize]
    }
}

pub type MeshId = usize;

#[derive(Clone, Copy)]
pub struct Mat {
    pub tint: [f32; 3],
    pub alpha: f32,
    pub glow: [f32; 3],
    /// how much `glow` shines through the tinted parts
    pub soft: f32,
    /// see OBJ_VS: 0 rigid, 1 jaw (open), 2 cloth (sway, phase, speed), 3 hem
    pub shape: [f32; 4],
    pub rough: f32,
    pub metal: f32,
    pub rim: f32,
    /// 0 solid, 1 a light, 2 glass bubble, 3 crystal
    pub style: f32,
}

impl Default for Mat {
    fn default() -> Self {
        Mat { tint: [1.0; 3], alpha: 1.0, glow: [0.0; 3], soft: 0.0, shape: [0.0; 4], rough: 0.35, metal: 0.0, rim: 0.5, style: 0.0 }
    }
}

#[derive(Clone, Copy)]
pub struct Item {
    pub mesh: MeshId,
    pub w: Mat4,
    pub mat: Mat,
}

#[derive(Clone, Copy)]
pub struct Light {
    pub pos: Vec3,
    pub reach: f32,
    pub col: [f32; 3],
}

#[derive(Clone, Copy)]
pub struct Fx {
    pub pos: Vec3,
    pub size: f32,
    pub col: [f32; 4],
    pub kind: f32,
    pub turn: f32,
    pub width: f32,
    pub seed: f32,
}

pub const GLOW: f32 = 0.0;
pub const SPARK: f32 = 1.0;
pub const RING: f32 = 2.0;
pub const FLAME: f32 = 3.0;
pub const SMOKE: f32 = 4.0;
pub const STAR: f32 = 5.0;
pub const FLAKE: f32 = 6.0;

/// Colours and light of a world.
#[derive(Clone, Copy)]
pub struct Look {
    pub style: f32,
    pub neon: [f32; 3],
    pub fill: [f32; 3],
    pub accent: [f32; 3],
    pub dot: [f32; 3],
    pub top: [f32; 3],
    pub horizon: [f32; 3],
    pub ground: [f32; 3],
    pub key_dir: Vec3,
    pub key: [f32; 3],
    pub key_i: f32,
    pub fog: f32,
    /// how far below the maze the world lies
    pub depth: f32,
    pub sky: f32,
}

#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: Vec3,
    pub at: Vec3,
    pub up: Vec3,
    pub fov: f32,
    /// shifts the picture on screen (-1..1), to leave room for side panels
    pub shift: Vec2,
}

impl Camera {
    pub fn view(&self) -> Mat4 {
        Mat4::look_at_rh(self.eye, self.at, self.up)
    }
    pub fn vp(&self, aspect: f32) -> Mat4 {
        let d = self.eye.distance(self.at);
        let p = Mat4::perspective_rh_gl(self.fov, aspect, (d * 0.25).max(0.1), d * 6.0 + 60.0);
        Mat4::from_translation(vec3(self.shift.x, self.shift.y, 0.0)) * p * self.view()
    }
}

pub struct Scene {
    pub time: f32,
    pub cam: Camera,
    pub look: Look,
    pub lights: Vec<Light>,
    pub solid: Vec<Item>,
    pub clear: Vec<Item>,
    /// solid things seen through: only their nearest surface shows
    pub ghost: Vec<Item>,
    pub fx: Vec<Fx>,
    pub dots: Vec<[f32; 4]>,
    pub dot_size: f32,
    /// x, z, height off the ground, radius
    pub feet: Vec<[f32; 4]>,
    /// draw the level's walls (0..1 how far they've risen), if any
    pub maze: Option<f32>,
    /// draw the polished floor
    pub floor: bool,
    /// 0 sharp .. 1 out of focus, for a backdrop behind menus
    pub blur: f32,
    /// draw nothing outside this stretch of x (the runners vanish into the tunnels)
    pub clip: (f32, f32),
    /// which of `solid` stand outside the maze, so the cut-off isn't for them
    pub outside: (usize, usize),
    pub flash: f32,
    pub panic: f32,
    pub pulse: f32,
    pub bloom: f32,
    pub expo: f32,
    pub vignette: f32,
    pub grade: [f32; 3],
    pub fade: f32,
    /// a ripple through the picture: centre (0..1), radius, strength
    pub shock: [f32; 4],
}

impl Scene {
    pub fn new(time: f32, look: Look, cam: Camera) -> Self {
        Scene {
            time,
            cam,
            look,
            lights: vec![],
            solid: vec![],
            clear: vec![],
            ghost: vec![],
            fx: vec![],
            dots: vec![],
            dot_size: 0.105,
            feet: vec![],
            maze: None,
            floor: false,
            blur: 0.0,
            clip: (-1e4, 1e4),
            outside: (0, 0),
            flash: 0.0,
            panic: 0.0,
            pulse: 0.0,
            bloom: 0.75,
            expo: 1.0,
            vignette: 0.85,
            grade: [1.0; 3],
            fade: 1.0,
            shock: [0.5, 0.5, 0.0, 0.0],
        }
    }

    pub fn put(&mut self, mesh: MeshId, w: Mat4, mat: Mat) {
        if mat.alpha < 0.999 || (mat.style > 1.5 && mat.style < 2.5) {
            self.clear.push(Item { mesh, w, mat });
        } else {
            self.solid.push(Item { mesh, w, mat });
        }
    }

    pub fn light(&mut self, pos: Vec3, reach: f32, col: [f32; 3], k: f32) {
        self.lights.push(Light { pos, reach, col: [col[0] * k, col[1] * k, col[2] * k] });
    }

    pub fn sprite(&mut self, kind: f32, pos: Vec3, size: f32, col: [f32; 3], a: f32) -> &mut Fx {
        self.fx.push(Fx { pos, size, col: [col[0], col[1], col[2], a], kind, turn: 0.0, width: 1.0, seed: 0.0 });
        self.fx.last_mut().unwrap()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Uni {
    vp: [f32; 16],
    w: [f32; 16],
    s: [[f32; 4]; 14],
    l: [[f32; 4]; 16],
    m: [[f32; 4]; 4],
    f: [[f32; 4]; 8],
}

struct Gpu {
    vb: BufferId,
    ib: BufferId,
    n: i32,
}

struct Target {
    pass: RenderPass,
    tex: TextureId,
    extra: Vec<TextureId>,
    w: u32,
    h: u32,
}

struct Targets {
    scene: Target,
    mirror: Option<Target>,
    chain: Vec<Target>,
    ups: Vec<Target>,
    out: Target,
    size: (u32, u32),
}

struct Pipes {
    obj: Pipeline,
    obj_clear: Pipeline,
    obj_depth: Pipeline,
    wall: Pipeline,
    floor: Pipeline,
    sky: Pipeline,
    dot: Pipeline,
    fx: Pipeline,
    down: Pipeline,
    up: Pipeline,
    fin: Pipeline,
}

const SHEET: u32 = 2048;
const MAX_FX: usize = 1400;
const MAX_DOTS: usize = 600;

/// A level's walls and light map, ready for the graphics card.
type Carved = (Vec<Builder>, (u16, u16, Vec<u8>));

pub struct Engine {
    pub quality: Quality,
    pipes: Pipes,
    pub lib: chars::Lib,
    meshes: Vec<Gpu>,
    noise: TextureId,
    black: TextureId,
    map: TextureId,
    walls: Vec<Gpu>,
    slab: Gpu,
    quad: MeshId,
    ball: MeshId,
    /// the land below each world, made when first seen
    lands: [Option<MeshId>; 5],
    fx_buf: BufferId,
    dot_buf: BufferId,
    targets: Option<Targets>,
    sheet: Target,
    sheet_at: (u32, u32, u32),
    sheet_used: bool,
    maze_key: u64,
    /// walls being sculpted on another thread
    job: Option<(u64, std::sync::mpsc::Receiver<Carved>)>,
    /// a map with no walls at all, for floors without a maze
    open: TextureId,
    pub logo: [Vec<MeshId>; 2],
    /// how wide the longer word is, in letter heights
    pub logo_w: f32,
    pub kit: tricks::Kit,
    pub props: play::Props,
    premul: macroquad::prelude::Material,
}

static mut ENGINE: Option<Engine> = None;

/// The 3D renderer, if this machine could start it.
#[allow(static_mut_refs)]
pub fn engine() -> Option<&'static mut Engine> {
    if CLASSIC.load(std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    // macroquad runs everything on one thread, as it does its own context
    unsafe { ENGINE.as_mut() }
}

/// The player chose the original flat look (Settings > Look).
/// Set when a boss hits the ground, until someone asks.
pub(crate) static LANDED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn boss_landed() -> bool {
    LANDED.swap(false, std::sync::atomic::Ordering::Relaxed)
}

static CLASSIC: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Switches between the new look and the original one. The 3D side is only loaded
/// when first needed; if it can't start, the original look stays.
pub fn set_classic(on: bool) {
    CLASSIC.store(on, std::sync::atomic::Ordering::Relaxed);
    if !on && engine().is_none() {
        start(auto_quality());
    }
}

/// The picture quality this machine should start with.
pub fn auto_quality() -> Quality {
    if crate::software_gl() {
        Quality::Lite
    } else if cfg!(target_os = "android") {
        Quality::Tv
    } else {
        Quality::Ultra
    }
}

/// Start (or restart at another quality). False if the graphics driver refuses: the
/// game then keeps its flat 2D drawing.
pub fn start(q: Quality) -> bool {
    unsafe {
        if let Some(mut e) = (*std::ptr::addr_of_mut!(ENGINE)).take() {
            e.close();
        }
    }
    match Engine::new(q) {
        Ok(e) => {
            unsafe { *std::ptr::addr_of_mut!(ENGINE) = Some(e) };
            true
        }
        Err(e) => {
            eprintln!("3D graphics unavailable, using the 2D look: {e}");
            false
        }
    }
}

/// Test against what's already drawn without adding to it (glass, glows).
fn see_through(on: bool) {
    unsafe { macroquad::miniquad::gl::glDepthMask(!on as u8) }
}

fn ctx() -> &'static mut dyn RenderingBackend {
    unsafe { macroquad::window::get_internal_gl().quad_context }
}

fn upload(c: &mut dyn RenderingBackend, b: &Builder) -> Gpu {
    Gpu {
        vb: c.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&b.v)),
        ib: c.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&b.i)),
        n: b.i.len() as i32,
    }
}

fn target(c: &mut dyn RenderingBackend, w: u32, h: u32, fmt: TextureFormat, depth: bool, msaa: i32) -> Target {
    let base = TextureParams { width: w, height: h, format: fmt, min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear, wrap: TextureWrap::Clamp, ..Default::default() };
    let tex = c.new_render_texture(base);
    let mut extra = vec![];
    let n = if msaa > 1 { msaa } else { 1 };
    let d = depth.then(|| {
        let d = c.new_render_texture(TextureParams { format: TextureFormat::Depth, sample_count: n, min_filter: FilterMode::Nearest, mag_filter: FilterMode::Nearest, ..base });
        extra.push(d);
        d
    });
    let pass = if msaa > 1 {
        let ms = c.new_render_texture(TextureParams { sample_count: msaa, ..base });
        extra.push(ms);
        c.new_render_pass_mrt(&[ms], Some(&[tex]), d)
    } else {
        c.new_render_pass(tex, d)
    };
    Target { pass, tex, extra, w, h }
}

fn drop_target(c: &mut dyn RenderingBackend, t: &Target) {
    c.delete_render_pass(t.pass);
}

impl Engine {
    fn new(q: Quality) -> Result<Engine, String> {
        use shaders::*;
        let c = ctx();
        let head = format!("#version 100\nprecision highp float;\n{}", q.header());
        let scene_u = |floor: bool| {
            let mut u = vec![
                UniformDesc::new("uVP", UniformType::Mat4),
                UniformDesc::new("uW", UniformType::Mat4),
                UniformDesc::new("uS", UniformType::Float4).array(14),
                UniformDesc::new("uL", UniformType::Float4).array(16),
                UniformDesc::new("uM", UniformType::Float4).array(4),
            ];
            if floor {
                u.push(UniformDesc::new("uF", UniformType::Float4).array(8));
            }
            u
        };
        let mut make = |name: &str, vs: String, fs: String, images: &[&str], uniforms: Vec<UniformDesc>| -> Result<ShaderId, String> {
            c.new_shader(ShaderSource::Glsl { vertex: &vs, fragment: &fs }, ShaderMeta { uniforms: UniformBlockLayout { uniforms }, images: images.iter().map(|s| s.to_string()).collect() })
                .map_err(|e| format!("{name}: {e}"))
        };
        let vs = |body: &str| format!("{head}{COMMON}{body}");
        let lit = |body: &str| format!("{head}{COMMON}{LIGHTING}{body}");
        let mapped = |body: &str| format!("{head}{COMMON}{LIGHTING}{MAP}{body}");
        let post = || vec![UniformDesc::new("uP", UniformType::Float4).array(4)];
        let s_obj = make("objects", vs(OBJ_VS), lit(OBJ_FS), &[], scene_u(false))?;
        let s_wall = make("walls", vs(WALL_VS), mapped(WALL_FS), &["tMap", "tNoise"], scene_u(false))?;
        let s_floor = make("floor", vs(FLOOR_VS), mapped(FLOOR_FS), &["tMap", "tNoise", "tRefl"], scene_u(true))?;
        let s_sky = make("sky", vs(SKY_VS), mapped(SKY_FS), &["tMap", "tNoise"], scene_u(false))?;
        let s_dot = make("dots", vs(DOT_VS), lit(DOT_FS), &[], scene_u(false))?;
        let s_fx = make("effects", vs(FX_VS), lit(FX_FS), &["tNoise"], scene_u(false))?;
        let s_down = make("bloom down", format!("{head}{POST_VS}"), format!("{head}{DOWN_FS}"), &["tA"], post())?;
        let s_up = make("bloom up", format!("{head}{POST_VS}"), format!("{head}{UP_FS}"), &["tA", "tB"], post())?;
        let s_fin = make("final", format!("{head}{POST_VS}"), format!("{head}{FINAL_FS}"), &["tA", "tB"], post())?;

        let attrs = [
            VertexAttribute::new("a_pos", VertexFormat::Float3),
            VertexAttribute::new("a_nrm", VertexFormat::Float3),
            VertexAttribute::new("a_uv", VertexFormat::Float2),
            VertexAttribute::new("a_col", VertexFormat::Float4),
        ];
        let over = Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha)));
        let solid = PipelineParams { depth_test: Comparison::LessOrEqual, depth_write: true, ..Default::default() };
        // (miniquad switches the depth test off altogether without depth_write: these write,
        // and `see_through` holds the writes back)
        let clear = PipelineParams { depth_test: Comparison::LessOrEqual, depth_write: true, color_blend: over, alpha_blend: over, ..Default::default() };
        let flat = PipelineParams { depth_test: Comparison::Always, depth_write: false, ..Default::default() };
        let one = [BufferLayout::default()];
        let inst = [BufferLayout::default(), BufferLayout { step_func: VertexStep::PerInstance, ..Default::default() }];
        let mut dot_attrs = attrs.to_vec();
        dot_attrs.push(VertexAttribute::with_buffer("i_a", VertexFormat::Float4, 1));
        let mut fx_attrs = dot_attrs.clone();
        fx_attrs.push(VertexAttribute::with_buffer("i_b", VertexFormat::Float4, 1));
        fx_attrs.push(VertexAttribute::with_buffer("i_c", VertexFormat::Float4, 1));
        let pipes = Pipes {
            obj: c.new_pipeline(&one, &attrs, s_obj, solid),
            obj_clear: c.new_pipeline(&one, &attrs, s_obj, clear),
            obj_depth: c.new_pipeline(&one, &attrs, s_obj, PipelineParams { color_write: (false, false, false, false), ..solid }),
            wall: c.new_pipeline(&one, &attrs, s_wall, solid),
            floor: c.new_pipeline(&one, &attrs, s_floor, solid),
            sky: c.new_pipeline(&one, &attrs, s_sky, solid),
            dot: c.new_pipeline(&inst, &dot_attrs, s_dot, solid),
            fx: c.new_pipeline(&inst, &fx_attrs, s_fx, clear),
            down: c.new_pipeline(&one, &attrs, s_down, flat),
            up: c.new_pipeline(&one, &attrs, s_up, flat),
            fin: c.new_pipeline(&one, &attrs, s_fin, flat),
        };

        let n = 256;
        let px = mesh::noise(n);
        let noise = c.new_texture_from_data_and_format(
            &px,
            TextureParams { width: n as u32, height: n as u32, format: TextureFormat::RGBA8, wrap: TextureWrap::Repeat, min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::Linear, allocate_mipmaps: true, ..Default::default() },
        );
        c.texture_generate_mipmaps(noise);
        let black = c.new_texture_from_rgba8(1, 1, &[0, 0, 0, 255]);
        let map = c.new_texture_from_rgba8(1, 1, &[255, 0, 0, 255]);
        let open = c.new_texture_from_rgba8(1, 1, &[255, 0, 0, 255]);

        let mut meshes = vec![];
        let mut add = |b: Builder| -> MeshId {
            meshes.push(upload(ctx(), &b));
            meshes.len() - 1
        };
        let lib = chars::Lib::new(&mut add);
        let mut b = Builder::new();
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            b.vert(vec3(x, y, 0.0), Vec3::Z, 0.0);
        }
        b.quad(0, 1, 2, 3);
        let quad = add(b);
        let mut b = Builder::new();
        b.sphere(if q == Quality::Lite { 8 } else { 14 }, if q == Quality::Lite { 5 } else { 9 });
        let ball = add(b);
        let mut logo = [vec![], vec![]];
        let mut logo_w = 1.0f32;
        for (k, word) in ["NUBBY", "NIBBLES"].iter().enumerate() {
            let words = mesh::Words::new(word, crate::font::HEAVY, 120.0);
            logo_w = logo_w.max(words.width);
            for b in words.build(0.045, 0.30) {
                logo[k].push(add(b));
            }
        }
        let kit = tricks::Kit::new(&mut add, mesh::Words::new("X2", crate::font::HEAVY, 80.0).build(0.06, 0.34));
        let word = |w: &str| mesh::Words::new(w, crate::font::HEAVY, 80.0).build(0.045, 0.22);
        let props = play::Props::new(&mut add, word("NEON CUP"), word("EMBER DOJO"));
        let c = ctx();
        let slab = upload(c, &world::slab());
        let fx_buf = c.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::empty::<[f32; 12]>(MAX_FX));
        let dot_buf = c.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::empty::<[f32; 4]>(MAX_DOTS));
        let sheet = target(c, SHEET, SHEET, TextureFormat::RGBA8, true, 1);
        let premul = macroquad::prelude::load_material(
            macroquad::prelude::ShaderSource::Glsl {
                vertex: "#version 100\nattribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; varying lowp vec2 uv; varying lowp vec4 color; uniform mat4 Model; uniform mat4 Projection; void main(){ gl_Position=Projection*Model*vec4(position,1); color=color0/255.0; uv=texcoord; }",
                fragment: "#version 100\nvarying lowp vec2 uv; varying lowp vec4 color; uniform sampler2D Texture; void main(){ gl_FragColor=texture2D(Texture,uv)*color; }",
            },
            macroquad::prelude::MaterialParams { pipeline_params: PipelineParams { color_blend: over, alpha_blend: over, ..Default::default() }, ..Default::default() },
        )
        .map_err(|e| format!("sheet: {e:?}"))?;
        Ok(Engine {
            quality: q,
            pipes,
            lib,
            meshes,
            noise,
            black,
            map,
            walls: vec![],
            slab,
            quad,
            ball,
            lands: [None; 5],
            fx_buf,
            dot_buf,
            targets: None,
            sheet,
            sheet_at: (0, 0, 0),
            sheet_used: false,
            maze_key: 0,
            job: None,
            open,
            logo,
            logo_w,
            kit,
            props,
            premul,
        })
    }

    fn close(&mut self) {
        let c = ctx();
        self.drop_targets();
        drop_target(c, &self.sheet);
        for g in self.meshes.iter().chain(&self.walls).chain(std::iter::once(&self.slab)) {
            c.delete_buffer(g.vb);
            c.delete_buffer(g.ib);
        }
        for t in [self.noise, self.black, self.map, self.open] {
            c.delete_texture(t);
        }
        c.delete_buffer(self.fx_buf);
        c.delete_buffer(self.dot_buf);
    }

    fn drop_targets(&mut self) {
        if let Some(t) = self.targets.take() {
            let c = ctx();
            drop_target(c, &t.scene);
            drop_target(c, &t.out);
            t.mirror.iter().chain(&t.chain).chain(&t.ups).for_each(|x| drop_target(c, x));
        }
    }

    /// Put up a level's walls. They take a moment to sculpt, so it's done on another
    /// thread: true once they're ready.
    pub fn set_maze(&mut self, m: &crate::maze::Maze) -> bool {
        // the tiles themselves are the key: story mazes share a seed
        let mut key = 0xcbf29ce484222325u64;
        for t in &m.tiles {
            key = (key ^ *t as u64).wrapping_mul(0x100000001b3);
        }
        if self.maze_key == key {
            return true;
        }
        if self.job.as_ref().map_or(true, |j| j.0 != key) {
            let (tx, rx) = std::sync::mpsc::channel();
            let m = m.clone();
            std::thread::spawn(move || {
                let f = mesh::Field::new(&m);
                let _ = tx.send((mesh::sculpt(&f), mesh::light_map(&f)));
            });
            self.job = Some((key, rx));
        }
        let Some((walls, (w, h, px))) = self.job.as_ref().and_then(|j| j.1.try_recv().ok()) else {
            return false;
        };
        self.job = None;
        self.maze_key = key;
        let c = ctx();
        for g in self.walls.drain(..) {
            c.delete_buffer(g.vb);
            c.delete_buffer(g.ib);
        }
        self.walls = walls.iter().filter(|b| !b.i.is_empty()).map(|b| upload(c, b)).collect();
        c.delete_texture(self.map);
        self.map = c.new_texture_from_data_and_format(
            &px,
            TextureParams { width: w as u32, height: h as u32, format: TextureFormat::RGBA8, wrap: TextureWrap::Clamp, min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear, ..Default::default() },
        );
        true
    }

    pub fn land(&mut self, style: usize) -> MeshId {
        if self.lands[style].is_none() {
            self.meshes.push(upload(ctx(), &mesh::land(style)));
            self.lands[style] = Some(self.meshes.len() - 1);
        }
        self.lands[style].unwrap()
    }

    fn uniforms(&self, s: &Scene, vp: Mat4, res: (f32, f32), direct: bool, mirror: bool) -> Uni {
        let k = &s.look;
        let eye = if mirror { s.cam.eye * vec3(1.0, -1.0, 1.0) } else { s.cam.eye };
        let v3 = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
        let key = k.key_dir.normalize();
        let mut u = Uni {
            vp: vp.to_cols_array(),
            w: Mat4::IDENTITY.to_cols_array(),
            s: [[0.0; 4]; 14],
            l: [[0.0; 4]; 16],
            m: [[0.0; 4]; 4],
            f: [[0.0; 4]; 8],
        };
        let lights = s.lights.len().min(8);
        u.s[0] = [eye.x, eye.y, eye.z, s.time];
        u.s[1] = [key.x, key.y, key.z, k.key_i];
        u.s[2] = v3(k.key, s.expo);
        u.s[3] = v3(k.top, k.style);
        u.s[4] = v3(k.horizon, k.fog);
        u.s[5] = v3(k.ground, lights as f32);
        u.s[6] = v3(k.neon, s.flash);
        u.s[7] = v3(k.fill, s.panic);
        u.s[8] = v3(k.accent, direct as u8 as f32);
        u.s[9] = [res.0, res.1, s.clip.0, s.clip.1];
        u.s[10] = [self.quality.shadows(), mirror as u8 as f32, s.fade, s.pulse];
        for (i, l) in s.lights.iter().take(8).enumerate() {
            u.l[i * 2] = [l.pos.x, l.pos.y, l.pos.z, l.reach];
            u.l[i * 2 + 1] = v3(l.col, 0.0);
        }
        for (i, f) in s.feet.iter().take(8).enumerate() {
            u.f[i] = *f;
        }
        u
    }

    fn push(c: &mut dyn RenderingBackend, u: &Uni) {
        c.apply_uniforms_from_bytes(u as *const Uni as *const u8, std::mem::size_of::<Uni>());
    }

    fn items(&self, c: &mut dyn RenderingBackend, u: &mut Uni, list: &[Item], outside: (usize, usize)) {
        let mut last = usize::MAX;
        let clip = (u.s[9][2], u.s[9][3]);
        for (i, it) in list.iter().enumerate() {
            let out = i >= outside.0 && i < outside.1;
            (u.s[9][2], u.s[9][3]) = if out { (-1e4, 1e4) } else { clip };
            let g = &self.meshes[it.mesh];
            if last != it.mesh {
                c.apply_bindings(&Bindings { vertex_buffers: vec![g.vb], index_buffer: g.ib, images: vec![] });
                last = it.mesh;
            }
            let m = &it.mat;
            u.w = it.w.to_cols_array();
            u.m = [
                [m.tint[0], m.tint[1], m.tint[2], m.alpha],
                [m.glow[0], m.glow[1], m.glow[2], m.soft],
                m.shape,
                [m.rough, m.metal, m.rim, m.style],
            ];
            Self::push(c, u);
            c.draw(0, g.n, 1);
        }
        (u.s[9][2], u.s[9][3]) = clip;
    }

    fn sprites(&self, c: &mut dyn RenderingBackend, u: &mut Uni, s: &Scene) {
        let n = s.fx.len().min(MAX_FX);
        if n == 0 {
            return;
        }
        let data: Vec<[f32; 12]> = s.fx[..n].iter().map(|f| [f.pos.x, f.pos.y, f.pos.z, f.size, f.col[0], f.col[1], f.col[2], f.col[3], f.kind, f.turn, f.width, f.seed]).collect();
        c.buffer_update(self.fx_buf, BufferSource::slice(&data));
        c.apply_pipeline(&self.pipes.fx);
        let g = &self.meshes[self.quad];
        c.apply_bindings(&Bindings { vertex_buffers: vec![g.vb, self.fx_buf], index_buffer: g.ib, images: vec![self.noise] });
        let inv = s.cam.view().inverse();
        u.w = inv.to_cols_array();
        Self::push(c, u);
        c.draw(0, g.n, n as i32);
    }

    fn pearls(&self, c: &mut dyn RenderingBackend, u: &mut Uni, s: &Scene, n: usize) {
        if n == 0 {
            return;
        }
        c.apply_pipeline(&self.pipes.dot);
        let g = &self.meshes[self.ball];
        c.apply_bindings(&Bindings { vertex_buffers: vec![g.vb, self.dot_buf], index_buffer: g.ib, images: vec![] });
        u.m[0] = [s.look.dot[0], s.look.dot[1], s.look.dot[2], 1.0];
        let small = matches!(self.quality, Quality::Lite | Quality::Tv);
        u.m[1] = if small { [s.dot_size * 1.28, 1.0, 0.0, 0.0] } else { [s.dot_size, 0.0, 0.0, 0.0] };
        Self::push(c, u);
        c.draw(0, g.n, n as i32);
    }

    fn fit_targets(&mut self, sw: u32, sh: u32) {
        let scale = match self.quality {
            Quality::Lite => (560.0 / sh as f32).min(1.0),
            Quality::Tv => (630.0 / sh as f32).min(1.0),
            Quality::High => (1080.0 / sh as f32).min(1.0),
            Quality::Ultra => (1600.0 / sh as f32).min(1.0),
        };
        let (w, h) = (((sw as f32 * scale) as u32).max(16), ((sh as f32 * scale) as u32).max(16));
        if self.targets.as_ref().map_or(false, |t| t.size == (w, h)) {
            return;
        }
        self.drop_targets();
        let c = ctx();
        let hdr = TextureFormat::RGBA16F;
        let msaa = if self.quality == Quality::Ultra { 4 } else { 1 };
        let mirror = match self.quality {
            Quality::Lite => None,
            Quality::Tv | Quality::High => Some(target(c, w / 3, h / 3, hdr, true, 1)),
            Quality::Ultra => Some(target(c, w / 2, h / 2, hdr, true, 1)),
        };
        let levels = [4, 5, 5, 6][self.quality as usize];
        let (mut chain, mut ups) = (vec![], vec![]);
        for k in 1..=levels {
            let (a, b) = ((w >> k).max(2), (h >> k).max(2));
            chain.push(target(c, a, b, hdr, false, 1));
            if k < levels {
                ups.push(target(c, a, b, hdr, false, 1));
            }
        }
        self.targets = Some(Targets { scene: target(c, w, h, hdr, true, msaa), mirror, chain, ups, out: target(c, w, h, TextureFormat::RGBA8, false, 1), size: (w, h) });
    }

    /// Draw a whole scene and put it on the screen.
    pub fn render(&mut self, s: &Scene) {
        let (sw, sh) = macroquad::miniquad::window::screen_size();
        self.fit_targets(sw as u32, sh as u32);
        let t = self.targets.as_ref().unwrap();
        let c = ctx();
        let aspect = t.size.0 as f32 / t.size.1 as f32;
        let vp = s.cam.vp(aspect);
        let nd = s.dots.len().min(MAX_DOTS);
        if nd > 0 {
            c.buffer_update(self.dot_buf, BufferSource::slice(&s.dots[..nd]));
        }
        let black = || PassAction::Clear { color: Some((0.0, 0.0, 0.0, 1.0)), depth: Some(1.0), stencil: None };
        let maze = s.maze.is_some();
        // the world upside down, for the floor to mirror
        if let (Some(m), true) = (&t.mirror, s.floor) {
            let flip = vp * Mat4::from_scale(vec3(1.0, -1.0, 1.0));
            let mut u = self.uniforms(s, flip, (m.w as f32, m.h as f32), false, true);
            c.begin_pass(Some(m.pass), black());
            if maze {
                self.walls(c, &mut u, s);
            }
            c.apply_pipeline(&self.pipes.obj);
            self.items(c, &mut u, &s.solid, s.outside);
            self.pearls(c, &mut u, s, nd);
            c.end_render_pass();
        }
        let mut u = self.uniforms(s, vp, (t.scene.w as f32, t.scene.h as f32), false, false);
        c.begin_pass(Some(t.scene.pass), black());
        if maze {
            self.walls(c, &mut u, s);
        }
        c.apply_pipeline(&self.pipes.obj);
        self.items(c, &mut u, &s.solid, s.outside);
        self.pearls(c, &mut u, s, nd);
        if s.floor {
            c.apply_pipeline(&self.pipes.floor);
            let mir = t.mirror.as_ref().map_or(self.black, |m| m.tex);
            c.apply_bindings(&Bindings { vertex_buffers: vec![self.slab.vb], index_buffer: self.slab.ib, images: vec![if maze { self.map } else { self.open }, self.noise, mir] });
            u.w = Mat4::IDENTITY.to_cols_array();
            Self::push(c, &u);
            c.draw(0, self.slab.n, 1);
        }
        // the sky last, only where nothing covers it
        {
            c.apply_pipeline(&self.pipes.sky);
            let g = &self.meshes[self.quad];
            c.apply_bindings(&Bindings { vertex_buffers: vec![g.vb], index_buffer: g.ib, images: vec![self.map, self.noise] });
            u.w = vp.inverse().to_cols_array();
            u.m[0] = [s.look.depth, s.look.sky, 0.0, 0.0];
            Self::push(c, &u);
            c.draw(0, g.n, 1);
        }
        if !s.ghost.is_empty() {
            c.apply_pipeline(&self.pipes.obj_depth);
            self.items(c, &mut u, &s.ghost, (0, 0));
        }
        see_through(true);
        if !s.ghost.is_empty() {
            c.apply_pipeline(&self.pipes.obj_clear);
            self.items(c, &mut u, &s.ghost, (0, 0));
        }
        if !s.clear.is_empty() {
            c.apply_pipeline(&self.pipes.obj_clear);
            self.items(c, &mut u, &s.clear, (0, 0));
        }
        self.sprites(c, &mut u, s);
        see_through(false);
        c.end_render_pass();
        self.develop(s, sw, sh);
    }

    fn walls(&self, c: &mut dyn RenderingBackend, u: &mut Uni, s: &Scene) {
        c.apply_pipeline(&self.pipes.wall);
        u.w = Mat4::IDENTITY.to_cols_array();
        u.m[0] = [s.maze.unwrap_or(1.0), 0.0, 0.0, 0.0];
        for g in &self.walls {
            c.apply_bindings(&Bindings { vertex_buffers: vec![g.vb], index_buffer: g.ib, images: vec![self.map, self.noise] });
            Self::push(c, u);
            c.draw(0, g.n, 1);
        }
    }

    /// Bloom, grade, and on to the screen.
    fn develop(&self, s: &Scene, sw: f32, sh: f32) {
        let t = self.targets.as_ref().unwrap();
        let c = ctx();
        let g = &self.meshes[self.quad];
        let run = |c: &mut dyn RenderingBackend, to: &Target, pipe: &Pipeline, images: Vec<TextureId>, p: [[f32; 4]; 4]| {
            c.begin_pass(Some(to.pass), PassAction::Nothing);
            c.apply_pipeline(pipe);
            c.apply_bindings(&Bindings { vertex_buffers: vec![g.vb], index_buffer: g.ib, images });
            c.apply_uniforms_from_bytes(p.as_ptr() as *const u8, 64);
            c.draw(0, g.n, 1);
            c.end_render_pass();
        };
        let mut src = (&t.scene).tex;
        let mut size = (t.scene.w, t.scene.h);
        for (k, d) in t.chain.iter().enumerate() {
            run(c, d, &self.pipes.down, vec![src], [[1.0 / size.0 as f32, 1.0 / size.1 as f32, if k == 0 { 1.0 } else { 0.0 }, 0.0], [0.0; 4], [0.0; 4], [0.0; 4]]);
            src = d.tex;
            size = (d.w, d.h);
        }
        for k in (0..t.ups.len()).rev() {
            run(c, &t.ups[k], &self.pipes.up, vec![src, t.chain[k].tex], [[0.5 / size.0 as f32, 0.5 / size.1 as f32, 0.85, 0.0], [0.0; 4], [0.0; 4], [0.0; 4]]);
            src = t.ups[k].tex;
            size = (t.ups[k].w, t.ups[k].h);
        }
        let n = t.chain.len() as f32;
        let grain = if self.quality == Quality::Lite { 0.0 } else { 0.014 };
        run(
            c,
            &t.out,
            &self.pipes.fin,
            vec![t.scene.tex, src],
            [
                [1.0 / t.scene.w as f32, 1.0 / t.scene.h as f32, s.bloom / n * 1.6, s.expo],
                [s.vignette, grain, if self.quality == Quality::Ultra { 0.006 } else { 0.0 }, s.time % 7.0],
                [s.grade[0], s.grade[1], s.grade[2], s.fade],
                [s.shock[0], s.shock[1], s.shock[2], if s.blur > 0.0 { -s.blur / n } else { s.shock[3] }],
            ],
        );
        let dpi = macroquad::miniquad::window::dpi_scale();
        let tex = macroquad::prelude::Texture2D::from_miniquad_texture(t.out.tex);
        macroquad::prelude::draw_texture_ex(
            &tex,
            0.0,
            0.0,
            macroquad::prelude::WHITE,
            macroquad::prelude::DrawTextureParams { dest_size: Some(vec2(sw / dpi, sh / dpi)), flip_y: true, ..Default::default() },
        );
    }

    /// Call once at the start of every frame.
    pub fn begin_frame(&mut self) {
        self.sheet_at = (0, 0, 0);
        self.sheet_used = false;
    }

    /// Draw a few sculpted pieces on to flat art: `s` seen by its own camera, in a
    /// square of `size` screen units round `at`.
    pub fn portrait(&mut self, s: &Scene, at: Vec2, size: f32, alpha: f32) {
        let dpi = macroquad::miniquad::window::dpi_scale();
        let px = ((size * dpi * if self.quality == Quality::Lite { 1.0 } else { 2.0 }).ceil() as u32).clamp(16, 1000);
        let (mut x, mut y, mut row) = self.sheet_at;
        if x + px > SHEET {
            x = 0;
            y += row;
            row = 0;
        }
        if y + px > SHEET {
            return; // the sheet is full: better a missing icon than a broken one
        }
        self.sheet_at = (x + px, y, row.max(px));
        let c = ctx();
        let first = !self.sheet_used;
        self.sheet_used = true;
        c.begin_pass(Some(self.sheet.pass), if first { PassAction::Clear { color: Some((0.0, 0.0, 0.0, 0.0)), depth: Some(1.0), stencil: None } } else { PassAction::Nothing });
        c.apply_viewport(x as i32, y as i32, px as i32, px as i32);
        c.apply_scissor_rect(x as i32, y as i32, px as i32, px as i32);
        let vp = s.cam.vp(1.0);
        let mut u = self.uniforms(s, vp, (px as f32, px as f32), true, false);
        c.apply_pipeline(&self.pipes.obj);
        self.items(c, &mut u, &s.solid, s.outside);
        see_through(true);
        if !s.clear.is_empty() {
            c.apply_pipeline(&self.pipes.obj_clear);
            self.items(c, &mut u, &s.clear, (0, 0));
        }
        self.sprites(c, &mut u, s);
        see_through(false);
        c.end_render_pass();
        let tex = macroquad::prelude::Texture2D::from_miniquad_texture(self.sheet.tex);
        macroquad::prelude::gl_use_material(&self.premul);
        macroquad::prelude::draw_texture_ex(
            &tex,
            at.x - size / 2.0,
            at.y - size / 2.0,
            macroquad::prelude::Color::new(alpha, alpha, alpha, alpha),
            macroquad::prelude::DrawTextureParams {
                dest_size: Some(vec2(size, size)),
                source: Some(Rect::new(x as f32, y as f32, px as f32, px as f32)),
                flip_y: true,
                ..Default::default()
            },
        );
        macroquad::prelude::gl_use_default_material();
    }
}

/// Seconds since the game started, for things that move whatever the game is doing.
pub fn now() -> f32 {
    get_time() as f32
}
