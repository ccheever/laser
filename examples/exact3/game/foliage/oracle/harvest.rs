use super::*;
use exact_game_3d::{Atmosphere, CloudShadow, Environment, Fill, Sun};
use exact_game_core::math::Vec3;
use std::fmt::Write;
#[test]
fn harvest() {
    let lighting = SceneLighting {
        sun: Sun::new(Vec3::new(0., -1., 0.), 80000.).shadows(false),
        fill: Fill::new(Vec3::new(0., -1., 0.), 0.),
        environment: Environment::day(),
        atmosphere: Atmosphere::default(),
        cloud_shadow: CloudShadow::default(),
    };
    let mut f = FoliageField::from_lighting(&lighting, RoadProfile::default());
    let mut v = String::new();
    for n in [0, 1, 1000, 10000, 40000, 100000, 160000, 160001, u32::MAX] {
        f.blade_count = n;
        writeln!(
            v,
            "pub fn test_fl_count{n}() -> bool:\n\treturn fl_count({n})=={}",
            f.validate().is_ok()
        )
        .unwrap();
    }
    let lit = SceneLighting {
        sun: Sun::new(Vec3::new(0.82, -0.26, 0.52).normalize_or_zero(), 95000.).shadows(true),
        fill: Fill::new(Vec3::new(-0.3, -0.8, -0.2), 10000.),
        environment: Environment::day(),
        atmosphere: Atmosphere {
            wind: [0.9, -0.4, 0.35, 2.4],
            ..Atmosphere::default()
        },
        cloud_shadow: CloudShadow::default(),
    };
    for (i, l) in [&lighting, &lit].into_iter().enumerate() {
        let base = FoliageField::from_lighting(l, RoadProfile::default());
        let mut input = base.encode();
        for (j, d) in [(0, l.sun.direction), (8, l.fill.direction)] {
            for (k, x) in [d.x, d.y, d.z].into_iter().enumerate() {
                input[(j + k) * 4..(j + k) * 4 + 4].copy_from_slice(&x.to_le_bytes());
            }
        }
        writeln!(v,"pub fn test_fl_scene{i}() -> bool:\n\tfacets fuel\n\tvar scene: FixedArray[u32, 52]=fixed_new()\n\tvar row: FixedArray[u32, 80]=fixed_new()\n\tvar bytes: FixedArray[u8, 320]=fixed_new()").unwrap();
        for (j, w) in input.chunks_exact(4).take(52).enumerate() {
            writeln!(
                v,
                "\tscene[{j}]={}",
                u32::from_le_bytes(w.try_into().unwrap())
            )
            .unwrap();
        }
        // Stale storage must not leak into the field or its encoding.
        writeln!(v,"\tfor j in 0..<80: row[j]=3735928559\n\tfor j in 0..<320: bytes[j]=170").unwrap();
        writeln!(v,"\tif not fl_field(scene: scene.as_slice(), edit dst: row.as_mut_slice()): return false\n\tif row[58]!={} or row[59]!={}: return false",base.blade_count,base.seed).unwrap();
        // Every other word, padding included, is the word Rust encodes.
        let words = base.encode();
        for (j, w) in words.chunks_exact(4).enumerate() {
            if j != 58 && j != 59 {
                writeln!(v, "\tif row[{j}]!={}: return false", u32::from_le_bytes(w.try_into().unwrap())).unwrap();
            }
        }
        writeln!(v,"\tif fl_validate(row.as_slice())!=0: return false\n\tif not fl_encode(row: row.as_slice(), edit dst: bytes.as_mut_slice()): return false\n\tif not fl_matches(got: bytes.as_slice(), want: {}): return false",literal(&base.encode())).unwrap();
        let mut rng = 1228u32;
        for count in [10000, 40000, 100000, 160000] {
            let mut changed = base;
            changed.blade_count = count;
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            changed.seed = rng;
            changed.translucency = -1.;
            changed.vortex_pull = f32::NAN;
            changed.road.rut_width = 0.001;
            changed.hero_extent_xz = [1., -2.];
            changed.ambient = -0.;
            changed.fill_illuminance = -1.;
            changed.sun_illuminance = -2.;
            writeln!(v, "\trow[58]={count}\n\trow[59]={rng}").unwrap();
            for (j, x) in [
                (62, -1f32),
                (63, f32::NAN),
                (47, 0.001),
                (66, 1.),
                (67, -2.),
                (19, -0.),
                (11, -1.),
                (3, -2.),
            ] {
                writeln!(v, "\trow[{j}]={}", x.to_bits()).unwrap();
            }
            writeln!(v,"\tfor j in 0..<320: bytes[j]=170\n\tif not fl_encode(row: row.as_slice(), edit dst: bytes.as_mut_slice()): return false\n\tif not fl_matches(got: bytes.as_slice(), want: {}): return false",literal(&changed.encode())).unwrap();
        }
        for (j, x) in [
            (44, 0f32),
            (45, -1.),
            (45, 0.),
            (46, f32::NAN),
            (47, -0.),
            (51, f32::INFINITY),
            (52, f32::MIN),
            (52, f32::NEG_INFINITY),
            (52, f32::NAN),
            (53, f32::MIN),
            (53, f32::NEG_INFINITY),
            (53, f32::NAN),
            (54, f32::MAX),
            (54, f32::INFINITY),
            (54, f32::NAN),
            (55, f32::MAX),
            (55, f32::INFINITY),
            (55, f32::NAN),
            (52, 150.),
            (53, 22.),
            (54, f32::NAN),
            (55, f32::NEG_INFINITY),
            (60, 0.),
            (61, -1.),
            (61, f32::INFINITY),
            (56, f32::NAN),
            (57, f32::INFINITY),
        ] {
            let mut bad = base;
            match j {
                44 => bad.road.road_half_width = x,
                45 => bad.road.verge_width = x,
                46 => bad.road.rut_offset = x,
                47 => bad.road.rut_width = x,
                51 => bad.road.road_curve = x,
                52 | 53 => bad.bounds_min_xz[j - 52] = x,
                54 | 55 => bad.bounds_max_xz[j - 54] = x,
                56 | 57 => bad.focus_xz[j - 56] = x,
                60 => bad.blade_height = x,
                _ => bad.blade_width = x,
            }
            let code = match bad.validate() {
                Ok(()) => 0,
                Err(msg) if msg.contains("non-finite values") => 1,
                Err(msg) if msg.starts_with("RoadProfile") => 2,
                Err(msg) if msg.contains("bounds") => 4,
                Err(msg) if msg.contains("blade_height") => 5,
                _ => panic!(),
            };
            writeln!(v,"\tif not fl_field(scene: scene.as_slice(), edit dst: row.as_mut_slice()): return false\n\trow[{j}]={}\n\tif fl_validate(row.as_slice())!={code}: return false",x.to_bits()).unwrap();
        }
        for bounds in [
            [150., -210., 150., 200.],
            [-150., 22., 150., 22.],
            [-150., 30., 150., 22.],
            [160., -210., 150., 200.],
            [-150., -210., 150., 22.],
        ] {
            let mut bad = base;
            bad.bounds_min_xz = [bounds[0], bounds[1]];
            bad.bounds_max_xz = [bounds[2], bounds[3]];
            let code = match bad.validate() {
                Ok(()) => 0,
                Err(msg) if msg.contains("bounds") => 4,
                _ => panic!(),
            };
            writeln!(v,"\tif not fl_field(scene: scene.as_slice(), edit dst: row.as_mut_slice()): return false").unwrap();
            for (j, x) in bounds.iter().enumerate() {
                writeln!(v, "\trow[{}]={}", 52 + j, f32::to_bits(*x)).unwrap();
            }
            writeln!(v, "\tif fl_validate(row.as_slice())!={code}: return false").unwrap();
        }
        writeln!(v,"\trow[58]=0\n\tif fl_validate(row.as_slice())!=3: return false\n\trow[58]=1000\n\trow[52]=f32_to_bits(10.0)\n\trow[53]=0\n\trow[54]=f32_to_bits(5.0)\n\trow[55]=f32_to_bits(10.0)\n\treturn fl_validate(row.as_slice())==4").unwrap();
    }
    for c in 0..4 {
        let text = FoliageFieldProducer::shader_source(c);
        let receiver = shadow_receiver_wgsl(c);
        writeln!(v,"pub fn test_fl_combined{c}() -> bool:\n\tvar wgsl: FixedArray[u8, {}]=fixed_new()\n\tif fl_source_size(a: {}, c: {})!=as_u64(wgsl.len): return false\n\tif not fl_source(cloud: {}, shadow: {}, edit dst: wgsl.as_mut_slice()): return false\n\tvar hash: u64=0xcbf29ce484222325\n\tfor i in 0..<wgsl.len: hash=(hash^as_u64(wgsl[i]))*%0x100000001b3\n\treturn hash=={}",
            text.len(),CLOUD_SHADOW_WGSL.len(),receiver.len(),
            literal(CLOUD_SHADOW_WGSL.as_bytes()),literal(receiver.as_bytes()),exact_game_core::data::fnv1a(text.as_bytes())).unwrap();
        writeln!(v,"pub fn test_fl_shader{c}() -> bool:\n\tif not fl_new({c}): return false\n\tif fl_shader_size(a: {}, b: {}, c: {}, d: {})!={}: return false",CLOUD_SHADOW_WGSL.len(),ROAD_PROFILE_WGSL.len(),receiver.len(),FOLIAGE_WGSL.len(),text.len()).unwrap();
        let n = if c == 0 { 12 } else { 14 };
        writeln!(v,"\tfor i in 0..<{n}:\n\t\tif fl_register(cascades: {c}, step: i)!=i+1: return false\n\tif fl_register(cascades: {c}, step: {n})!=0: return false\n\tif fl_last({c})!={}: return false\n\treturn not fl_sample(cascades: {c}, index: {c})",if c==0{3}else{c-1}).unwrap();
    }
    for (i, (wind, speed)) in [
        (0f32, 0.),
        (0.0001, -0.0001),
        (-0.00011, 0.),
        (0., 0.00011),
        (f32::NAN, 0.),
        (0.35, 0.),
    ]
    .into_iter()
    .enumerate()
    {
        let mut producer = FoliageFieldProducer::new(1);
        let mut f = FoliageField::from_lighting(&lit, RoadProfile::default());
        f.wind[2] = wind;
        f.cloud_packed[1][2] = speed;
        producer.held = Some((
            Owner::Instance {
                scope: (0, 0),
                key: vec![0u8].into(),
            },
            f,
        ));
        writeln!(v,"pub fn test_fl_until{i}() -> bool:\n\treturn fl_until(held: true, wind: f32_from_bits({}), cloud: f32_from_bits({}))=={}",wind.to_bits(),speed.to_bits(),producer.until(ViewId(0)).map_or(0,|t|t.0)).unwrap();
    }
    v.push_str(include_str!("private.lsrk"));
    std::fs::write(std::env::var("VECTORS").unwrap(), v).unwrap();
}
fn literal(bytes: &[u8]) -> String {
    let text = bytes
        .iter()
        .map(|b| format!("\\x{b:02x}"))
        .collect::<String>();
    format!("b\"{text}\"")
}
