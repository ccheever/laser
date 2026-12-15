fn digest(bytes: impl IntoIterator<Item = u8>) -> u32 {
    bytes.into_iter().fold(2166136261u32, |h, x| {
        (h ^ u32::from(x)).wrapping_mul(16777619)
    })
}
fn main() {
    use exact_game_3d::{Atmosphere, CloudShadow, Environment, Fill, Sun};
    let lighting = SceneLighting {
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
    };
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
        println!("@export_abi\npub fn test_grid{i}() -> bool:\n\treturn replay_grid(g: TrGrid(cascades: {c}, x: {:?}, z: {z:?}, right: {x:?}, back: {b:?}, sx: {n}, sz: {n}), expected: {})",-x,digest(v.into_iter().chain(t.into_iter().flat_map(u32::to_le_bytes))));
        let src = ProceduralTerrain::shader_source(c);
        println!("// shader {c} {} {}", src.len(), digest(src.bytes()));
    }
}
