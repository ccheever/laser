use exact_game_terrain::ProceduralTerrain;
use exact_game_terrain::RoadProfile;
fn main() {
    cases();
    println!("@export_abi\npub fn test_curve() -> bool:\n\tvar r=tr_default()\n\tr.curve=3.5");
    let r = RoadProfile {
        road_curve: 3.5,
        ..RoadProfile::default()
    };
    let nan = std::hint::black_box(f32::NAN);
    println!("\tlet nan=f32_from_bits(0x7fc00000)\n\tlet c=tr_center(r:, z: nan)\n\tlet h=tr_elevation(r:, x: nan, z: 1.0)");
    println!("\tif (c!=c)!={} or (h!=h)!={}: return false", r.center_x(nan).is_nan(), r.elevation(nan, 1.).is_nan());
    println!("\tif f32_to_bits(tr_center(r:, z: f32_from_bits(0x80000000)))!={}: return false", r.center_x(-0.).to_bits());
    for i in -8..=8 {
        let z = i as f32 * 5.;
        println!(
            "\tif f32_to_bits(tr_center(r:, z: f32_from_bits({})))!={}: return false",
            z.to_bits(),
            r.center_x(z).to_bits()
        );
    }
    println!("\treturn true");
}
fn cases() {
    let mut seed = 747u32;
    for (group, (curve, step, dz, n)) in [(0., 0.6, 4., 10), (3.5, 1.25, 5., 8)]
        .into_iter()
        .enumerate()
    {
        let r = RoadProfile {
            road_curve: curve,
            ..RoadProfile::default()
        };
        for j in -n..=n {
            let z = j as f32 * dz;
            println!("@export_abi\npub fn test_height{group}_{}() -> bool:\n\tvar r=tr_default()\n\tr.curve={curve:?}",j+n);
            for i in -n..=n {
                let x = i as f32 * step;
                println!("\tif f32_to_bits(tr_elevation(r:, x: f32_from_bits({}), z: f32_from_bits({})))!={}: return false",x.to_bits(),z.to_bits(),r.elevation(x,z).to_bits());
            }
            println!("\treturn true");
        }
    }
    println!("@export_abi\npub fn test_samples() -> bool:\n\tvar r=tr_default()\n\tr.width=0.01");
    let r = RoadProfile {
        rut_width: 0.01,
        ..RoadProfile::default()
    };
    for f in r.packed().into_iter().flatten() {
        println!("\t// {}", f.to_bits())
    }
    println!("\tvar w: FixedArray[u32,8]=fixed_new()\n\tif tr_pack(r:, edit dst: w.as_mut_slice())!=8: return false");
    for (i, f) in r.packed().into_iter().flatten().enumerate() {
        println!("\tif w[{i}]!={}: return false", f.to_bits());
    }
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed as i32 as f32 / 12345678.;
        println!(
            "\tif f32_to_bits(tr_elevation(r:, x: f32_from_bits({}), z: -20.0))!={}: return false",
            x.to_bits(),
            r.elevation(x, -20.).to_bits()
        );
    }
    println!("\treturn true");
    let r = RoadProfile::default();
    let m = u32::MAX;
    for (i, (c, x, z, right, back, sx, sz)) in [
        (4, -10., -10., 10., 10., 4, 4),
        (0, 10., -10., -10., 10., 4, 4),
        (0, -10., -10., 10., 10., 0, 4),
        (0, -2e38, -2e38, 2e38, 2e38, 16, 16),
        (0, -10., -10., 10., 10., m, 4),
        (0, -10., -10., 10., 10., 5000, 5000),
        (0, 0., 0., 1., 1., m, m),
        (3, 0., 0., 1., 1., 1999, 1999),
        (0, 0., 0., 2e38, 1., 1, 1),
        (0, 0., 0., f32::from_bits(1), 1., 2, 1),
        (0, 0., 0., f32::MAX, 1., 25, 1),
    ]
    .into_iter()
    .enumerate()
    {
        let err = ProceduralTerrain::try_new(c, [x, z], [right, back], sx, sz, r).err();
        let code = match err.as_deref() {
            None => 0,
            Some(e) if e.contains("cascades") => 3,
            Some(e) if e.contains("min_xz") => 4,
            Some(e) if e.contains("spans") => 5,
            Some(e) if e.contains("seg_x >=") => 6,
            Some(e) if e.contains("count overflows") => 9,
            Some(e) if e.contains("exceeds limit") => 10,
            Some(e) if e.contains("step size") => 11,
            Some(e) if e.contains("grid coordinates") => 12,
            _ => panic!(),
        };
        println!("@export_abi\npub fn test_config{i}() -> bool:\n\t// {err:?}\n\tvar sizes: FixedArray[u64,2]=fixed_new()\n\treturn tr_new(g: TrGrid(cascades: {c}, x: f32_from_bits({}), z: f32_from_bits({}), right: f32_from_bits({}), back: f32_from_bits({}), sx: {sx}, sz: {sz}), r: tr_default(), narrow: false, edit sizes: sizes.as_mut_slice())=={code}",x.to_bits(),z.to_bits(),right.to_bits(),back.to_bits());
    }
    for (i, (a, v, w)) in [
        (0., 0., 1.),
        (1., -1., 1.),
        (1., 0., 0.),
        (1., 0., 1.),
        (1., f32::INFINITY, 1.),
    ]
    .into_iter()
    .enumerate()
    {
        let r = RoadProfile {
            road_half_width: a,
            verge_width: v,
            rut_width: w,
            ..RoadProfile::default()
        };
        let err = r.validate().err();
        let code = err
            .as_deref()
            .map_or(0, |s| if s.contains("non-finite") { 1 } else { 2 });
        println!("@export_abi\npub fn test_road{i}() -> bool:\n\t// {err:?}\n\tvar r=tr_default()\n\tr.half={a:?}\n\tr.verge=f32_from_bits({})\n\tr.width={w:?}\n\treturn tr_validate(r)=={code}",v.to_bits());
    }
}
