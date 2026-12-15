mod k {
    include!(env!("PORT_ABI"));
}
#[cfg(not(exact_baked_shaders))]
use exact_game_3d::{shadow_receiver_wgsl, CLOUD_SHADOW_WGSL};
use exact_game_3d::{SceneLighting, SHADOW_PASSES};
use exact_game_core::math::Vec3;
use exact_game_core::{components, Owner, Tick, ViewId};
use exact_game_render_core::{
    Batch, Changes, Draw, Filter, GeometryId, Pass, PassTarget, PayloadId, Pipeline, PipelineId,
    Producer, Records, Registrar, Reported, Role, Sampled, VertexFormat, ViewMath,
};

/// World-scope procedural prairie and dirt-road terrain parameters.
///
/// Construct via [`TerrainPatch::from_lighting`] from the scene's authoritative
/// [`SceneLighting`] (`P12`, zero `E0253`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainPatch {
    pub toward_sun: [f32; 3],
    pub sun_illuminance: f32,
    pub sun_colour: [f32; 3],
    pub fill_toward: [f32; 3],
    pub fill_illuminance: f32,
    pub fill_colour: [f32; 3],
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
    pub ground: [f32; 3],
    pub ambient: f32,
    pub cloud_packed: [[f32; 4]; 3],
    pub road: RoadProfile,
    /// Linear albedo of dry compacted dirt road.
    pub road_colour: [f32; 3],
    /// Linear albedo of darker compressed wheel ruts.
    pub rut_colour: [f32; 3],
    /// Linear albedo of prairie soil & wheat stubble under the foliage field.
    pub soil_colour: [f32; 3],
    /// Linear albedo of dusty roadside grass/weed verge.
    pub verge_colour: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoadProfile {
    /// Half-width of the dirt roadbed in metres (e.g. `2.7` -> `5.4` m wide road).
    pub road_half_width: f32,
    /// Width of the soft grass/weed verge flanking each side of the road (metres).
    pub verge_width: f32,
    /// Distance of left and right tire ruts from the road centreline (metres).
    pub rut_offset: f32,
    /// Half-width of each depressed tire track (metres).
    pub rut_width: f32,
    /// Depth of the recessed twin tire ruts (metres).
    pub rut_depth: f32,
    /// Gentle prairie hill amplitude outside the road corridor (metres).
    pub hill_amp: f32,
    /// Spatial frequency of prairie undulations (`1/m`).
    pub hill_freq: f32,
    /// Gentle sinusoidal lateral meander amplitude of the road (metres; `0.0` straight).
    pub road_curve: f32,
}

components! { looks: [TerrainPatch], }
pub use self::list as terrain_list;

pub(crate) const TERRAIN_SHADER_VERSION: u32 = 0xa00d_11af;

/// Maximum grid vertices admitted by [`ProceduralTerrain`] (matching `Shape::try_heightfield_bounds`).
pub const MAX_TERRAIN_VERTICES: usize = 4_000_000;

#[cfg(exact_baked_shaders)]
pub const ROAD_PROFILE_WGSL: &str = "";
#[cfg(not(exact_baked_shaders))]
pub const ROAD_PROFILE_WGSL: &str = include_str!("road.wgsl");
fn refusal(e: u32, n: u64) -> Result<(), String> {
    Err(match e {
        0 => return Ok(()),
        1 => "RoadProfile contains non-finite values",
        2 => "RoadProfile requires positive road_half_width/rut_width and non-negative verge_width",
        3 => "ProceduralTerrain cascades must be 0..=3",
        4 => "ProceduralTerrain requires finite min_xz < max_xz",
        5 => "ProceduralTerrain requires finite positive XZ spans",
        6 => "ProceduralTerrain requires seg_x >= 1 and seg_z >= 1",
        7 => "ProceduralTerrain seg_x overflows",
        8 => "ProceduralTerrain seg_z overflows",
        9 => "ProceduralTerrain vertex count overflows",
        10 => {
            return Err(format!(
                "ProceduralTerrain vertex count {n} exceeds limit {MAX_TERRAIN_VERTICES}"
            ))
        }
        11 => "ProceduralTerrain step size dx/dz must be finite and positive",
        12 => "ProceduralTerrain grid coordinates must remain finite",
        14 => "terrain vertex coordinate is non-finite",
        _ => panic!("terrain ABI length"),
    }
    .into())
}
impl Default for RoadProfile {
    fn default() -> Self {
        let r = k::tr_default().unwrap();
        Self {
            road_half_width: r.half,
            verge_width: r.verge,
            rut_offset: r.offset,
            rut_width: r.width,
            rut_depth: r.depth,
            hill_amp: r.amp,
            hill_freq: r.freq,
            road_curve: r.curve,
        }
    }
}
impl RoadProfile {
    fn row(&self) -> k::TrRoad {
        k::TrRoad {
            half: self.road_half_width,
            verge: self.verge_width,
            offset: self.rut_offset,
            width: self.rut_width,
            depth: self.rut_depth,
            amp: self.hill_amp,
            freq: self.hill_freq,
            curve: self.road_curve,
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        refusal(k::tr_validate(&self.row()).unwrap(), 0)
    }
    pub fn center_x(&self, z: f32) -> f32 {
        k::tr_center(&self.row(), z).unwrap()
    }
    pub fn elevation(&self, x: f32, z: f32) -> f32 {
        k::tr_elevation(&self.row(), x, z).unwrap()
    }
    pub fn packed(&self) -> [[f32; 4]; 2] {
        let mut d = [0; 8];
        k::tr_pack(&self.row(), &mut d).unwrap();
        std::array::from_fn(|i| std::array::from_fn(|j| f32::from_bits(d[4 * i + j])))
    }
}
impl TerrainPatch {
    pub fn from_lighting(l: &SceneLighting, road: RoadProfile) -> Self {
        let vec = |v: Vec3| [v.x, v.y, v.z];
        let mut p = Self {
            toward_sun: vec(l.sun.direction),
            sun_illuminance: l.sun.illuminance,
            sun_colour: l.sun.colour,
            fill_toward: vec(l.fill.direction),
            fill_illuminance: l.fill.illuminance,
            fill_colour: l.fill.colour,
            zenith: l.environment.zenith,
            horizon: l.environment.horizon,
            ground: l.environment.ground,
            ambient: l.environment.ambient,
            cloud_packed: l.cloud_shadow.packed(),
            road,
            road_colour: [0.; 3],
            rut_colour: [0.; 3],
            soil_colour: [0.; 3],
            verge_colour: [0.; 3],
        };
        let mut a = p.words();
        k::tr_patch(&mut a).unwrap();
        let rgb = |at: usize| a[at..at + 3].try_into().unwrap();
        p.toward_sun = rgb(0);
        p.fill_toward = rgb(7);
        p.road_colour = rgb(36);
        p.rut_colour = rgb(39);
        p.soil_colour = rgb(42);
        p.verge_colour = rgb(45);
        p
    }
    fn words(&self) -> [f32; 48] {
        let mut a = [0.; 48];
        let mut i = 0;
        for v in [
            &self.toward_sun[..],
            &[self.sun_illuminance],
            &self.sun_colour,
            &self.fill_toward,
            &[self.fill_illuminance],
            &self.fill_colour,
            &self.zenith,
            &self.horizon,
            &self.ground,
            &[self.ambient],
            &self.cloud_packed[0],
            &self.cloud_packed[1],
            &self.cloud_packed[2],
            &self.road_colour,
            &self.rut_colour,
            &self.soil_colour,
            &self.verge_colour,
        ] {
            a[i..i + v.len()].copy_from_slice(v);
            i += v.len();
        }
        a
    }
    fn encode(&self) -> [u8; 256] {
        let mut b = [0; 256];
        assert_eq!(
            k::tr_encode(&self.road.row(), &self.words().map(f32::to_bits), &mut b).unwrap(),
            0
        );
        b
    }
}
pub struct ProceduralTerrain {
    g: k::TrGrid,
    r: k::TrRoad,
    sizes: [u64; 2],
    state: [u32; 3],
    held: Option<Owner>,
    payload: Option<PayloadId>,
    geometry: Option<GeometryId>,
    pipelines: [Option<PipelineId>; 4],
}
impl ProceduralTerrain {
    pub fn try_new(
        cascades: u32,
        min: [f32; 2],
        max: [f32; 2],
        sx: u32,
        sz: u32,
        road: RoadProfile,
    ) -> Result<Self, String> {
        let g = k::TrGrid {
            cascades,
            x: min[0],
            z: min[1],
            right: max[0],
            back: max[1],
            sx,
            sz,
        };
        let r = road.row();
        let mut sizes = [0; 2];
        refusal(
            k::tr_new(&g, &r, usize::BITS == 32, &mut sizes).unwrap(),
            sizes[0],
        )?;
        Ok(Self {
            g,
            r,
            sizes,
            state: [0; 3],
            held: None,
            payload: None,
            geometry: None,
            pipelines: [None; 4],
        })
    }
    pub fn new(c: u32, min: [f32; 2], max: [f32; 2], sx: u32, sz: u32, r: RoadProfile) -> Self {
        Self::try_new(c, min, max, sx, sz, r).unwrap_or_else(|e| panic!("{e}"))
    }
    fn try_build_mesh(&self) -> Result<(Vec<u8>, Vec<u32>), String> {
        let [v, i] = self.sizes.map(|n| usize::try_from(n).unwrap());
        let mut bytes = vec![0; v * 24];
        let mut idx = vec![0; i];
        refusal(
            k::tr_mesh(&self.g, &self.r, &mut vec![0.; v], &mut bytes, &mut idx).unwrap(),
            0,
        )?;
        Ok((bytes, idx))
    }
    #[cfg(not(exact_baked_shaders))]
    pub(crate) fn shader_source(c: u32) -> String {
        let shadow = shadow_receiver_wgsl(c);
        let fill = |dst: &mut [u8]| {
            k::tr_shader(CLOUD_SHADOW_WGSL.as_bytes(), shadow.as_bytes(), dst).unwrap()
        };
        let mut bytes = vec![0; fill(&mut []) as usize];
        fill(&mut bytes);
        String::from_utf8(bytes).unwrap()
    }
}
impl Producer for ProceduralTerrain {
    fn register(&mut self, r: &mut Registrar<'_>) {
        let mut p = [0; 15];
        let n = k::tr_register(self.g.cascades, &mut p).unwrap();
        let layout = [VertexFormat::Float32x3; 2];
        for &op in &p[..n as usize] {
            match op {
                0 => r.name("procedural-terrain"),
                1 => r.look::<TerrainPatch>(),
                2 => r.displayed_tick(),
                3 => r.deadline(),
                4 => r.payload(p[11] as usize),
                5 => r.shader_part(p[14], &[p[13], p[12]]),
                6 => {
                    exact_game_render_core::shader_baked_or!(r, Self::shader_source(p[13]));
                }
                7 => {
                    let (v, i) = self.try_build_mesh().unwrap_or_else(|e| panic!("{e}"));
                    self.geometry = Some(r.geometry(&layout, v, Some(i)));
                }
                8 => {
                    self.pipelines[1] = Some(r.pipeline(
                        Pipeline::new(Role::DepthOnly, "terrain_depth_vs", &layout).cull_back(),
                    ));
                    self.pipelines[2] = Some(
                        r.pipeline(
                            Pipeline::new(Role::Color, "terrain_vs", &layout)
                                .fragment("terrain_fs")
                                .cull_back()
                                .linear(),
                        ),
                    );
                }
                9 => r.comparison_sampler(p[14], Filter::Linear),
                10 => {
                    let mut sun = Pipeline::new(Role::Color, "terrain_vs", &layout)
                        .fragment("terrain_fs_sun")
                        .cull_back()
                        .linear();
                    for (i, name) in SHADOW_PASSES[..p[13] as usize].iter().enumerate() {
                        sun = sun.samples(u32::try_from(i).unwrap(), name, Sampled::Depth);
                    }
                    self.pipelines[3] = Some(r.pipeline(sun));
                }
                _ => unreachable!(),
            }
        }
    }
    fn sync(&mut self, changes: &Changes<'_>, out: &mut Records<'_>) {
        let view = out.view().is_some();
        if view {
            k::tr_sync(&mut self.state, true, false, false, &self.r, 0).unwrap();
            return;
        }
        for (owner, value) in changes.of::<TerrainPatch>() {
            let same = self.held.as_ref() == Some(owner);
            let (road, speed) = value
                .map(|p| (p.road.row(), p.cloud_packed[1][2].to_bits()))
                .unwrap_or((self.r, 0));
            let op =
                k::tr_sync(&mut self.state, view, value.is_some(), same, &road, speed).unwrap();
            if op == 16 {
                value
                    .unwrap()
                    .road
                    .validate()
                    .expect("valid TerrainPatch road");
            }
            if op & 1 != 0 {
                self.payload = Some(out.payload(&value.unwrap().encode()));
            }
            if op & 2 != 0 {
                out.update_payload(self.payload.unwrap(), &value.unwrap().encode());
            }
            if op & 4 != 0 {
                out.remove(&self.held.take().unwrap(), 0);
            }
            if op & 8 != 0 {
                out.set(owner, 0, Draw::new(0).payload(self.payload.unwrap()));
                self.held = Some(owner.clone());
            }
        }
    }
    fn until(&self, _: ViewId) -> Option<Tick> {
        match k::tr_until(&self.state).unwrap() {
            0 => None,
            t => Some(Tick(t)),
        }
    }
    fn report(&self, _: &ViewMath, _: &mut Reported<'_>) {
        k::tr_report().unwrap();
    }
    fn draw(&self, role: Role, pass: &mut Pass<'_>) {
        let role = match role {
            Role::DepthOnly => 1,
            Role::Color => 2,
            _ => 0,
        };
        let c = self.g.cascades;
        let reads = SHADOW_PASSES[..c as usize]
            .last()
            .is_some_and(|s| pass.reads(s));
        let id = k::tr_draw(
            self.geometry.is_some(),
            role,
            pass.name().as_bytes(),
            matches!(pass.target(), PassTarget::Linear(..)),
            c,
            reads,
        )
        .unwrap();
        if let Some(p) = self.pipelines[id as usize] {
            pass.draw(Batch::new(p, self.geometry.unwrap()).keys(0..1));
        }
    }
}
