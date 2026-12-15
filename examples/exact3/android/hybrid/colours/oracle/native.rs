use crate::{dynamic_colours::DynamicPalette, material::material_background_rgba};
use exact_scene::Material;
use std::hint::black_box;
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
fn roll(s: &mut u32) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    *s
}
#[test]
fn ah_generated() {
    let mode = std::env::var("AH_MODE").unwrap();
    if mode == "capture" {
        return;
    }
    let path = std::env::var("AH_RESULTS").unwrap();
    let mut seed = 0x9d3e_2b15;
    if mode == "bench" {
        let mut data = String::new();
        let mut inputs = [0i32; 24];
        for v in &mut inputs {
            *v = roll(&mut seed) as i32
        }
        let raw = inputs.map(|v| v as u32);
        for _ in 0..9 {
            let t = std::time::Instant::now();
            for _ in 0..200000 {
                black_box(DynamicPalette::from_words(black_box(&inputs)).unwrap());
            }
            let rust = t.elapsed().as_nanos();
            let t = std::time::Instant::now();
            for _ in 0..200000 {
                let mut dst = [0; 24];
                assert!(k::ah_dynamic_colours_from_words(black_box(&raw), &mut dst).unwrap());
                black_box(dst);
            }
            data += &format!("{rust} {}\n", t.elapsed().as_nanos());
        }
        std::fs::write(path, data).unwrap();
        return;
    }
    let (mut total, mut accepted, mut painted) = (0, 0, 0);
    let mut input = [0i32; 32];
    for i in 0..1_000_000 {
        for v in &mut input {
            *v = roll(&mut seed) as i32
        }
        let n = if i % 3 == 0 { (i / 3) % 33 } else { 24 };
        let raw = input.map(|v| v as u32);
        let mut dst = [0; 24];
        let got = k::ah_dynamic_colours_from_words(&raw[..n], &mut dst).unwrap();
        let want = DynamicPalette::from_words(&input[..n]);
        assert_eq!(got, want.is_some(), "palette {n} {raw:?}");
        if let Some(p) = want {
            assert_eq!(crate::dynamic_colours::palette(Some(&p)), dst, "{raw:?}");
            accepted += 1;
        }
        let row = [
            if i % 4 == 0 {
                raw[0]
            } else if i % 2 == 0 {
                0
            } else {
                raw[0] % 39
            },
            raw[1] % 16,
            raw[2] % 2,
            raw[3],
            raw[4],
        ];
        let mat = Material {
            material: row[0],
            button_style: row[1],
            tinted: row[2],
            tint_light: row[3],
            tint_dark: row[4],
            ..Default::default()
        };
        let dark = raw[5] & 1 != 0;
        let want = material_background_rgba(&mat, dark);
        let got = k::ah_material_background_rgba(&row, dark).unwrap();
        assert_eq!(
            want.map_or(0, |v| 0x100000000 | v as u64),
            got,
            "{mat:?} {dark}"
        );
        painted += usize::from(want.is_some());
        total += 1;
    }
    std::fs::write(
        path,
        format!("palette {total} {accepted}\nmaterial {total} {painted}\n"),
    )
    .unwrap();
}
