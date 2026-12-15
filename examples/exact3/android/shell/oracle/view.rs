use exact_android_shell::{Insets, RawViewFacts};
include!(concat!(env!("ASH_ABI"), "/raw.rs"));

pub fn emit() {
    println!("pub fn test_ash_view() -> bool:");
    println!("\tvar r: FixedArray[u32, 16]=fixed_new()");
    println!("\tvar d: FixedArray[u32, 9]=fixed_new()");
    let standard = raw(1);
    let mut cases = vec![];
    for density in [1., 1.5, 2., 2.5, 2.625, 2.75, 3., 3.5, 4.] {
        for w in [1, 8192, 401] {
            cases.push(RawViewFacts {
                width_px: w,
                height_px: 8193 - w,
                density,
                ..standard
            });
        }
    }
    for density in [
        0.,
        -0.,
        -1.,
        f32::NAN,
        f32::INFINITY,
        f32::MAX,
        f32::from_bits(1),
        1e-38,
    ] {
        cases.push(RawViewFacts {
            density,
            ..standard
        });
    }
    for (width_px, height_px) in [(0, 1), (1, 0), (8193, 1), (1, 8193), (1, 1), (8192, 8192)] {
        cases.push(RawViewFacts {
            width_px,
            height_px,
            ..standard
        });
    }
    cases.push(RawViewFacts {
        width_px: 1,
        height_px: 1,
        density: 1e-30,
        caption: Insets([u32::MAX; 4]),
        ..standard
    });
    let mut seed = 70479u32;
    for _ in 0..8 {
        let mut rect = || {
            Insets(std::array::from_fn(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                seed
            }))
        };
        cases.push(RawViewFacts {
            status: rect(),
            navigation: rect(),
            caption: rect(),
            cutout: rect(),
            ..standard
        });
    }
    let mut last = [0; 16];
    for v in cases {
        let (w, h, bits) = (v.width_px, v.height_px, v.density.to_bits());
        for (j, x) in [v.status, v.navigation, v.caption, v.cutout]
            .into_iter()
            .flat_map(|r| r.0)
            .enumerate()
        {
            if last[j] != x {
                println!("\tr[{j}]={x}");
                last[j] = x;
            }
        }
        let answer = v.derive();
        println!("\tif ash_derive(w: {w}, h: {h}, bits: {bits}, rects: r.as_slice(), edit dest: d.as_mut_slice())!={}: return false",answer.is_some());
        if let Some(f) = answer {
            let words = f
                .pixels
                .into_iter()
                .chain([f.density.to_bits()])
                .chain(f.points.map(f32::to_bits))
                .chain(f.safe_area.map(f32::to_bits));
            for (i, x) in words.enumerate() {
                println!("\tif d[{i}]!={x}: return false");
            }
        }
    }
    println!("\treturn true");
}
