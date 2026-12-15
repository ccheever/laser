#[cfg(not(exact_baked_shaders))]
use exact_game_3d::{shadow_receiver_wgsl, CLOUD_SHADOW_WGSL};
use exact_game_3d::{SceneLighting, SHADOW_PASSES};
use exact_game_core::{components, Owner, Tick, ViewId};
use exact_game_render_core::{
    Batch, Changes, Draw, Filter, GeometryId, Pass, PassTarget, PayloadId, Pipeline, PipelineId,
    Producer, Records, Registrar, Reported, Role, Sampled, VertexFormat, ViewMath,
};
use exact_game_terrain::RoadProfile;

/// Maximum blades in a single [`FoliageField`] record (`21` vertices/blade).
pub const MAX_BLADE_COUNT: u32 = 160_000;
const PAYLOAD_BYTES: usize = 20 * 16; // 20 vec4f = 320 bytes

/// Single-record multi-tier GPU-procedural wheat/grass field look.
///
/// Construct via [`FoliageField::from_lighting`] from the scene's single
/// authoritative [`SceneLighting`] (`P12`, zero `E0253`). At most one active
/// [`FoliageField`] per world is permitted (enforced fail-closed so `first_instance == 0`
/// works without `Capabilities::BASE_INSTANCE`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoliageField {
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
    pub wind: [f32; 4],
    pub cloud_packed: [[f32; 4]; 3],
    pub road: RoadProfile,
    /// Outer field bounds `[min_x, min_z]` in metres.
    pub bounds_min_xz: [f32; 2],
    /// Outer field bounds `[max_x, max_z]` in metres.
    pub bounds_max_xz: [f32; 2],
    /// Camera-near hero tier centre XZ (metres).
    pub focus_xz: [f32; 2],
    /// Half-width (X) and forward depth (Z) of the dense foreground hero tier (metres).
    pub hero_extent_xz: [f32; 2],
    /// Total blade count (`1..=160_000`) split 60% hero / 40% far prairie in one draw.
    pub blade_count: u32,
    /// Mean stalk height in metres (typical `0.85..1.35`).
    pub blade_height: f32,
    /// Mean stalk width at base in metres (typical `0.045..0.08`).
    pub blade_width: f32,
    /// Backlit golden subsurface translucency multiplier (`0.0..=3.0`).
    pub translucency: f32,
    /// World XZ location of storm vortex for inward swirling stalk lean.
    pub vortex_xz: [f32; 2],
    /// Strength of vortex inflow pull (`0.0..=2.0`).
    pub vortex_pull: f32,
    /// Axis-aligned exclusion yard `[min_x, min_z, max_x, max_z]` (e.g. farmhouse footprint).
    pub exclude_yard: [f32; 4],
    /// Linear base stem albedo.
    pub base_colour: [f32; 3],
    /// Linear golden wheat-ear tip albedo.
    pub tip_colour: [f32; 3],
    /// Deterministic placement RNG seed.
    pub seed: u32,
}

impl FoliageField {
    pub fn from_lighting(l: &SceneLighting, road: RoadProfile) -> Self {
        let mut input = [0; 52];
        let mut row = [0; 80];
        let a = l.sun.direction;
        let b = l.fill.direction;
        input[0..4].copy_from_slice(&[a.x, a.y, a.z, l.sun.illuminance].map(f32::to_bits));
        input[4..7].copy_from_slice(&l.sun.colour.map(f32::to_bits));
        input[8..12].copy_from_slice(&[b.x, b.y, b.z, l.fill.illuminance].map(f32::to_bits));
        input[12..15].copy_from_slice(&l.fill.colour.map(f32::to_bits));
        input[16..19].copy_from_slice(&l.environment.zenith.map(f32::to_bits));
        input[19] = l.environment.ambient.to_bits();
        input[20..23].copy_from_slice(&l.environment.horizon.map(f32::to_bits));
        input[24..27].copy_from_slice(&l.environment.ground.map(f32::to_bits));
        input[28..32].copy_from_slice(&l.atmosphere.wind.map(f32::to_bits));
        for (to, value) in input[32..44]
            .iter_mut()
            .zip(l.cloud_shadow.packed().as_flattened())
        {
            *to = value.to_bits();
        }
        input[44..52].copy_from_slice(&road_words(road));
        assert!(k::fl_field(&input, &mut row).unwrap());
        let v = row.map(f32::from_bits);
        Self {
            toward_sun: v[0..3].try_into().unwrap(),
            sun_illuminance: v[3],
            sun_colour: v[4..7].try_into().unwrap(),
            fill_toward: v[8..11].try_into().unwrap(),
            fill_illuminance: v[11],
            fill_colour: v[12..15].try_into().unwrap(),
            zenith: v[16..19].try_into().unwrap(),
            ambient: v[19],
            horizon: v[20..23].try_into().unwrap(),
            ground: v[24..27].try_into().unwrap(),
            wind: v[28..32].try_into().unwrap(),
            cloud_packed: std::array::from_fn(|i| v[32 + 4 * i..36 + 4 * i].try_into().unwrap()),
            road,
            bounds_min_xz: [v[52], v[53]],
            bounds_max_xz: [v[54], v[55]],
            focus_xz: [v[56], v[57]],
            blade_count: row[58],
            seed: row[59],
            blade_height: v[60],
            blade_width: v[61],
            translucency: v[62],
            vortex_pull: v[63],
            vortex_xz: [v[64], v[65]],
            hero_extent_xz: [v[66], v[67]],
            exclude_yard: v[68..72].try_into().unwrap(),
            base_colour: v[72..75].try_into().unwrap(),
            tip_colour: v[76..79].try_into().unwrap(),
        }
    }
    fn words(&self) -> [u32; 80] {
        let mut v = [0f32; 80];
        v[..3].copy_from_slice(&self.toward_sun);
        v[3] = self.sun_illuminance;
        v[4..7].copy_from_slice(&self.sun_colour);
        v[8..11].copy_from_slice(&self.fill_toward);
        v[11] = self.fill_illuminance;
        v[12..15].copy_from_slice(&self.fill_colour);
        v[16..19].copy_from_slice(&self.zenith);
        v[19] = self.ambient;
        v[20..23].copy_from_slice(&self.horizon);
        v[24..27].copy_from_slice(&self.ground);
        v[28..32].copy_from_slice(&self.wind);
        v[32..44].copy_from_slice(self.cloud_packed.as_flattened());
        v[52..54].copy_from_slice(&self.bounds_min_xz);
        v[54..56].copy_from_slice(&self.bounds_max_xz);
        v[56..58].copy_from_slice(&self.focus_xz);
        v[60..64].copy_from_slice(&[
            self.blade_height,
            self.blade_width,
            self.translucency,
            self.vortex_pull,
        ]);
        v[64..66].copy_from_slice(&self.vortex_xz);
        v[66..68].copy_from_slice(&self.hero_extent_xz);
        v[68..72].copy_from_slice(&self.exclude_yard);
        v[72..75].copy_from_slice(&self.base_colour);
        v[76..79].copy_from_slice(&self.tip_colour);
        let mut r = v.map(f32::to_bits);
        r[44..52].copy_from_slice(&road_words(self.road));
        r[58] = self.blade_count;
        r[59] = self.seed;
        r
    }
    pub fn validate(&self) -> Result<(), String> {
        Err(match k::fl_validate(&self.words()).unwrap(){
        0=>return Ok(()),
        1=>"RoadProfile contains non-finite values".into(),
        2=>"RoadProfile requires positive road_half_width/rut_width and non-negative verge_width".into(),
        3=>format!("FoliageField blade_count {} must be in 1..={MAX_BLADE_COUNT}",self.blade_count),
        4=>"FoliageField requires finite bounds_min_xz < bounds_max_xz".into(),
        5=>"FoliageField requires positive finite blade_height and blade_width".into(),
        _=>unreachable!(),
    })
    }
}
fn road_words(r: RoadProfile) -> [u32; 8] {
    [
        r.road_half_width,
        r.verge_width,
        r.rut_offset,
        r.rut_width,
        r.rut_depth,
        r.hill_amp,
        r.hill_freq,
        r.road_curve,
    ]
    .map(f32::to_bits)
}
components! { looks: [FoliageField], }
pub use self::list as foliage_list;


/// Deterministic shader-source version pinned to the combined `fnv1a` digest
/// across `cascades in 0..=3` by normal-build unit tests (`LLP 1233.000` D1.4).
pub(crate) const FOLIAGE_SHADER_VERSION: u32 = 0x7faa_5427;

/// Direct single-record GPU-instanced foliage producer (`Draw::count`).
pub struct FoliageFieldProducer {
    cascades: u32,
    dummy: Option<GeometryId>,
    base_depth: Option<PipelineId>,
    counted_depth: Option<PipelineId>,
    base_color: Option<PipelineId>,
    counted_color: Option<PipelineId>,
    counted_shadow: Option<PipelineId>,
    payload: Option<PayloadId>,
    held: Option<Owner>,
    state: [u32; 5],
}
impl FoliageFieldProducer {
    pub fn new(cascades: u32) -> Self {
        assert!(
            k::fl_new(cascades).unwrap(),
            "FoliageFieldProducer cascades must be 0..=3"
        );
        Self {
            cascades,
            dummy: None,
            base_depth: None,
            counted_depth: None,
            base_color: None,
            counted_color: None,
            counted_shadow: None,
            payload: None,
            held: None,
            state: [0; 5],
        }
    }
    #[cfg(debug_assertions)]
    pub fn seeded_excess_work(mut self) -> Self {
        assert!(k::fl_seed(&mut self.state).unwrap());
        self
    }
    #[cfg(not(exact_baked_shaders))]
    pub(crate) fn shader_source(cascades: u32) -> String {
        let shadow = shadow_receiver_wgsl(cascades);
        let cloud = CLOUD_SHADOW_WGSL.as_bytes();
        let n = k::fl_source_size(
            u32::try_from(cloud.len()).expect("cloud shader exceeds K input capacity"),
            u32::try_from(shadow.len()).expect("shadow shader exceeds K input capacity"),
        ).unwrap();
        let size = u32::try_from(n).expect("combined shader exceeds K output capacity");
        let mut bytes = vec![0; usize::try_from(size).unwrap()];
        assert!(k::fl_source(cloud, shadow.as_bytes(), &mut bytes).unwrap());
        String::from_utf8(bytes).unwrap()
    }
}
impl Producer for FoliageFieldProducer {
    fn register(&mut self, r: &mut Registrar<'_>) {
        let layout = [VertexFormat::Float32];
        for i in 0.. {
            match k::fl_register(self.cascades, i).unwrap() {
                0 => break,
                1 => r.name("foliage-field"),
                2 => r.look::<FoliageField>(),
                3 => r.displayed_tick(),
                4 => r.deadline(),
                5 => r.payload(k::fl_size().unwrap() as usize),
                6 => r.shader_part(1, &[self.cascades, k::fl_version().unwrap()]),
                7 => {
                    exact_game_render_core::shader_baked_or!(r, Self::shader_source(self.cascades))
                }
                8 => self.dummy = Some(r.geometry(&layout, vec![0; 4], None)),
                9 => {
                    self.base_depth = Some(r.pipeline(Pipeline::new(
                        Role::DepthOnly,
                        "foliage_depth_vs",
                        &layout,
                    )))
                }
                10 => {
                    self.counted_depth = Some(r.pipeline(
                        Pipeline::new(Role::DepthOnly, "foliage_depth_vs", &[]).procedural(),
                    ))
                }
                11 => {
                    self.base_color = Some(
                        r.pipeline(
                            Pipeline::new(Role::Color, "foliage_vs", &layout)
                                .fragment("foliage_fs")
                                .linear(),
                        ),
                    )
                }
                12 => {
                    self.counted_color = Some(
                        r.pipeline(
                            Pipeline::new(Role::Color, "foliage_vs", &[])
                                .procedural()
                                .fragment("foliage_fs")
                                .linear(),
                        ),
                    )
                }
                13 => r.comparison_sampler(1, Filter::Linear),
                14 => {
                    let mut p = Pipeline::new(Role::Color, "foliage_vs", &[])
                        .procedural()
                        .fragment("foliage_fs_sun")
                        .linear();
                    for j in 0.. {
                        if !k::fl_sample(self.cascades, j).unwrap() {
                            break;
                        }
                        p = p.samples(j, SHADOW_PASSES[j as usize], Sampled::Depth);
                    }
                    self.counted_shadow = Some(r.pipeline(p));
                }
                _ => unreachable!(),
            }
        }
    }
    fn sync(&mut self, changes: &Changes<'_>, out: &mut Records<'_>) {
        for step in 0.. {
            let phase = k::fl_phase(out.view().is_some(), step).unwrap();
            if phase == 0 {
                break;
            }
            for (owner, value) in changes.of::<FoliageField>() {
                let row = value.map(FoliageField::words).unwrap_or([0; 80]);
                let action = k::fl_sync(
                    phase,
                    value.is_some(),
                    self.state[0] != 0,
                    self.held.as_ref() == Some(owner),
                    k::fl_validate(&row).unwrap() == 0,
                    self.state[1] != 0,
                )
                .unwrap();
                match action {
                    0 => continue,
                    1 => {
                        out.remove(owner, 0);
                        self.held = None
                    }
                    2 | 3 => {
                        let mut bytes = [0; PAYLOAD_BYTES];
                        assert!(k::fl_encode(&row, &mut bytes).unwrap());
                        match action {
                            2 => self.payload = Some(out.payload(&bytes)),
                            _ => out.update_payload(self.payload.unwrap(), &bytes),
                        }
                        let id = self.payload.unwrap();
                        for _ in 0..k::fl_extra(self.state[4] != 0, row[58]).unwrap() {
                            out.update_payload(id, &bytes);
                        }
                        out.set(owner, 0, Draw::new(0).payload(id).count(row[58]));
                        self.held = Some(owner.clone());
                    }
                    4 => value.unwrap().validate().expect("valid FoliageField"),
                    5 => panic!(
                        "FoliageFieldProducer permits at most one active FoliageField per world"
                    ),
                    _ => unreachable!(),
                }
                assert!(k::fl_commit(action, &row, &mut self.state).unwrap());
            }
        }
    }
    fn until(&self, _: ViewId) -> Option<Tick> {
        match k::fl_until(
            self.state[0] != 0,
            f32::from_bits(self.state[2]),
            f32::from_bits(self.state[3]),
        )
        .unwrap()
        {
            0 => None,
            t => Some(Tick(t)),
        }
    }
    fn report(&self, _: &ViewMath, _: &mut Reported<'_>) {
        assert_eq!(k::fl_report().unwrap(), 0)
    }
    fn draw(&self, role: Role, pass: &mut Pass<'_>) {
        let role = match role {
            Role::DepthOnly => 1,
            Role::Color => 2,
            _ => 0,
        };
        let sampled = SHADOW_PASSES
            .get(k::fl_last(self.cascades).unwrap() as usize)
            .is_some_and(|name| pass.reads(name));
        let choice = k::fl_draw(
            self.state[0] != 0,
            self.dummy.is_some(),
            role,
            pass.name() == "post.depth",
            matches!(pass.target(), PassTarget::Linear(..)),
            self.cascades,
            sampled,
        )
        .unwrap();
        let (base, counted) = match choice {
            1 => (self.base_depth, self.counted_depth),
            2 => (self.base_color, self.counted_color),
            3 => (self.base_color, self.counted_shadow),
            _ => return,
        };
        if let (Some(b), Some(c)) = (base, counted) {
            pass.draw(
                Batch::new(b, self.dummy.unwrap())
                    .counted(c, k::fl_vertices().unwrap())
                    .keys(0..1),
            );
        }
    }
}
#[cfg(all(test, not(exact_baked_shaders)))]
#[test]
fn foliage_shader_version_pins_source_digest() {
    let mut combined = String::new();
    for c in 0..=3 {
        combined.push_str(&FoliageFieldProducer::shader_source(c));
    }
    let digest = exact_game_core::data::fnv1a(combined.as_bytes()) as u32;
    assert_eq!(
        FOLIAGE_SHADER_VERSION, digest,
        "bump FOLIAGE_SHADER_VERSION to 0x{digest:08x} when foliage WGSL changes"
    );
}
