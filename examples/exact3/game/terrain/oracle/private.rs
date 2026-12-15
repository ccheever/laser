fn digest(bytes: impl IntoIterator<Item = u8>) -> u32 {
    bytes.into_iter().fold(2166136261u32, |h, x| {
        (h ^ u32::from(x)).wrapping_mul(16777619)
    })
}
fn lighting() -> SceneLighting {
    use exact_game_3d::{Atmosphere, CloudShadow, Environment, Fill, Sun};
    SceneLighting {
        sun: Sun::new(Vec3::new(0.8, -0.3, 0.5).normalize_or_zero(), 90000.).shadows(true),
        fill: Fill::new(Vec3::new(-0.3, -0.8, -0.2), 10000.),
        environment: Environment::day(),
        atmosphere: Atmosphere::default(),
        cloud_shadow: CloudShadow {
            origin_xz: [0., -20.],
            storm_axis_xz: [1., 0.],
            coverage: 0.4,
            scale: 0.01,
            speed: 0.,
            min_transmittance: 0.25,
            storm_split: 0.8,
            cloud_base_m: 80.,
            tick_hz: 60.,
        },
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("frame") {
        producer_report();
        return;
    }
    let lighting = lighting();
    let patch = TerrainPatch::from_lighting(&lighting, RoadProfile::default());
    println!("// {patch:?}");
    let mut input = vec![];
    for dir in [lighting.sun.direction, lighting.fill.direction] {
        input.extend([dir.x, dir.y, dir.z]);
    }
    let mut words = vec![0.; 48];
    words[..3].copy_from_slice(&input[..3]);
    words[7..10].copy_from_slice(&input[3..]);
    words[3] = lighting.sun.illuminance;
    words[4..7].copy_from_slice(&lighting.sun.colour);
    words[10] = lighting.fill.illuminance;
    words[11..14].copy_from_slice(&lighting.fill.colour);
    words[14..17].copy_from_slice(&lighting.environment.zenith);
    words[17..20].copy_from_slice(&lighting.environment.horizon);
    words[20..23].copy_from_slice(&lighting.environment.ground);
    words[23] = lighting.environment.ambient;
    for (i, v) in lighting
        .cloud_shadow
        .packed()
        .into_iter()
        .flatten()
        .enumerate()
    {
        words[24 + i] = v;
    }
    println!(
        "@export_abi\npub fn test_payload() -> bool:\n\tvar a: FixedArray[f32,48]=fixed_new()"
    );
    for (i, x) in words.iter().enumerate() {
        println!("\ta[{i}]=f32_from_bits({})", x.to_bits());
    }
    println!(
        "\treturn replay_payload(edit a: a.as_mut_slice(), expected: {})",
        digest(patch.encode())
    );
    for (i, (c, x, z, b, n)) in [
        (0, 40., -80., 20., 16u32),
        (1, 40., -80., 20., 16),
        (2, 40., -80., 20., 16),
        (3, 40., -80., 20., 16),
        (3, 60., -100., 20., 24),
        (0, 1., -1., 1., 1),
    ]
    .into_iter()
    .enumerate()
    {
        let producer = ProceduralTerrain::new(c, [-x, z], [x, b], n, n, RoadProfile::default());
        let (v, t) = producer.try_build_mesh().unwrap();
        println!(
            "@export_abi\npub fn test_grid{i}() -> bool:\n\treturn replay_grid(g: TrGrid(cascades: {c}, x: {:?}, z: {z:?}, right: {x:?}, back: {b:?}, sx: {n}, sz: {n}), expected: {})",
            -x,
            digest(
                v.into_iter()
                    .chain(t.into_iter().flat_map(u32::to_le_bytes))
            )
        );
        let src = ProceduralTerrain::shader_source(c);
        println!("// shader {c} {} {}", src.len(), digest(src.bytes()));
    }
    edge_payloads(lighting);
    edge_normals();
}

// Compare the individual encoded words, including both representations of zero.
// Exercise cloud component four in each packed row independently of lighting.
fn edge_payloads(mut lighting: SceneLighting) {
    lighting.cloud_shadow.storm_axis_xz = [0., 1.];
    for (i, value) in [-0., 0., -1., f32::NAN, f32::from_bits(1), 1.]
        .into_iter()
        .enumerate()
    {
        lighting.sun.illuminance = value;
        lighting.fill.illuminance = value;
        lighting.environment.ambient = value;
        let patch = TerrainPatch::from_lighting(&lighting, RoadProfile::default());
        let bytes = patch.encode();
        println!(
            "@export_abi\npub fn test_lighting{i}() -> bool:\n\tvar a: FixedArray[u32,48]=fixed_new()\n\tvar b: FixedArray[u8,256]=fixed_new()"
        );
        for at in [3, 10, 23] {
            println!("\ta[{at}]={}", value.to_bits());
        }
        for (j, f) in patch.cloud_packed.into_iter().flatten().enumerate() {
            println!("\ta[{}]={}", 24 + j, f.to_bits());
        }
        println!(
            "\tif tr_encode(r: tr_default(),a: a.as_slice(),edit bytes: b.as_mut_slice())!=0: return false"
        );
        for j in [3, 11, 19].into_iter().chain(28..40) {
            let at = j * 4;
            let word = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
            println!("\tif b.as_slice().read_u32_le({at})!={word}: return false");
        }
        println!("\treturn true");
    }
}

fn edge_normals() {
    let road = RoadProfile {
        road_half_width: 3.5,
        verge_width: 1.5,
        rut_offset: 1.,
        rut_width: 0.45,
        rut_depth: 0.06,
        hill_amp: 10.,
        hill_freq: 10.,
        road_curve: 0.,
    };
    let floor = 1e-5_f32;
    for (i, step) in [5e-5, floor.next_down(), floor, floor.next_up()]
        .into_iter()
        .enumerate()
    {
        let grid = ProceduralTerrain::new(1, [0.; 2], [step; 2], 1, 1, road);
        let (bytes, _) = grid.try_build_mesh().unwrap();
        println!("@export_abi\npub fn test_normal_floor{i}() -> bool:");
        println!("\tlet step=f32_from_bits({})", step.to_bits());
        println!("\tlet g=TrGrid(cascades: 1,x: 0.0,z: 0.0,right: step,back: step,sx: 1,sz: 1)");
        println!(
            "\tlet r=TrRoad(half: 3.5,verge: 1.5,offset: 1.0,width: 0.45,depth: 0.06,amp: 10.0,freq: 10.0,curve: 0.0)"
        );
        println!(
            "\tvar v: FixedArray[u8,96]=fixed_new()\n\tvar h: FixedArray[f32,4]=fixed_new()\n\tvar t: FixedArray[u32,6]=fixed_new()"
        );
        println!(
            "\tif tr_mesh(g:,r:,edit heights: h.as_mut_slice(),edit bytes: v.as_mut_slice(),edit idx: t.as_mut_slice())!=0: return false"
        );
        for (j, word) in bytes.chunks_exact(4).enumerate() {
            println!(
                "\tif v.as_slice().read_u32_le({})!={}: return false",
                j * 4,
                u32::from_le_bytes(word.try_into().unwrap())
            );
        }
        println!("\treturn true");
    }
}

// A device-free renderer drives actual producer calls in both probes.
// This also observes callbacks such as report that have no return value.
fn producer_report() {
    use exact_game_core::*;
    use exact_game_render_core::{Renderer, ScheduledPass};
    use exact_gpu_device::Capabilities;
    struct Scene;
    impl Game for Scene {
        type Args = ();
        fn registration() -> Registration {
            Registration::new().list(terrain_list())
        }
        fn setup(_: &mut World, _: &()) {}
        fn tick(_: &mut World, _: &Input, _: &()) {}
        fn view(_: &Read, v: &mut ViewTick) {
            v.camera(Camera::new(
                exact_game_core::math::Pose::IDENTITY,
                Lens::perspective(1.0, 0.2),
            ));
        }
        fn present(_: &Read, p: &mut Present, _: &Settings) {
            let mut lights = lighting();
            lights.cloud_shadow.speed = 2.;
            let patch = TerrainPatch::from_lighting(&lights, RoadProfile::default());
            p.global(|out| {
                out.instance("terrain").look(patch);
            });
        }
    }
    let mut sim = Sim::new::<Scene>((), 1, Identity::default()).unwrap();
    let mut view = View::new(
        ViewId(0),
        Size {
            width: 48.,
            height: 48.,
        },
        1.,
    );
    let mut renderer = Renderer::new(Capabilities::default(), 1, 1);
    let terrain = ProceduralTerrain::new(0, [-1.; 2], [1.; 2], 2, 2, RoadProfile::default());
    println!("deadline {:?}", terrain.until(ViewId(0)));
    // Delegate the real callbacks and observe until after synchronization.
    struct Observed(ProceduralTerrain);
    impl Producer for Observed {
        fn register(&mut self, r: &mut Registrar<'_>) {
            self.0.register(r)
        }
        fn sync(&mut self, changes: &Changes<'_>, out: &mut Records<'_>) {
            self.0.sync(changes, out);
            if out.view().is_none() {
                println!(
                    "held deadline {:?}",
                    self.0.until(ViewId(0)).map(|tick| tick.0)
                );
            }
        }
        fn until(&self, view: ViewId) -> Option<Tick> {
            self.0.until(view)
        }
        fn report(&self, math: &ViewMath, out: &mut Reported<'_>) {
            self.0.report(math, out)
        }
        fn draw(&self, role: Role, pass: &mut Pass<'_>) {
            self.0.draw(role, pass)
        }
    }
    renderer.add(Observed(terrain));
    renderer.advance(&mut sim, &mut [&mut view], 2, &Settings::default());
    println!("totals {:?}", renderer.report(&sim, &view, 1.).totals);
    for pass in [
        ScheduledPass::depth_only().named("post.depth"),
        ScheduledPass::depth_only().named("post.other"),
        ScheduledPass::color().target(PassTarget::Linear("scene", [48, 48])),
    ] {
        let totals = renderer.report_scheduled(&sim, &view, 1., &[pass]).totals;
        println!("scheduled {totals:?}");
    }
}
