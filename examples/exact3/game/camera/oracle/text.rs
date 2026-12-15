// K renders refusal text with Rust's f32 Display and Debug, decimal
// integers and the Debug form of a lens. Compare every template that takes
// an argument with Rust's own formatting on generated and boundary inputs.
#[allow(dead_code, unused_imports, non_camel_case_types, clippy::all)]
mod abi {
    include!(concat!(env!("CAM_LIB"), "/abi/camera.rs"));
}
use abi::ffi;
use exact_game_core::{math::Vec2, Lens};

fn k(fields: [u32; 7]) -> String {
    let mut b = [0u8; 512];
    let n = ffi::cam_message(&fields, 0, &mut b).unwrap();
    String::from_utf8(b[..n as usize].to_vec()).unwrap()
}
fn lens(perspective: bool, v: [f32; 4]) -> Lens {
    // The variants are non-exhaustive. Overwrite the public fields so that
    // invalid values reach the Debug form unvalidated.
    let mut l = if perspective {
        Lens::perspective(1., 1.)
    } else {
        Lens::orthographic(1.)
    };
    match &mut l {
        Lens::Orthographic { height, shift, .. } => {
            *height = v[0];
            *shift = Vec2::new(v[2], v[3]);
        }
        Lens::Perspective {
            fov_y, near, shift, ..
        } => {
            *fov_y = v[0];
            *near = v[1];
            *shift = Vec2::new(v[2], v[3]);
        }
        _ => unreachable!(),
    }
    l
}
fn main() {
    let mut seed = 0x6d2b79f5u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut edges: Vec<u32> = vec![
        0, 0x8000_0000, 1, 0x8000_0001, 0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0xffc0_0000,
        0x7f7f_ffff, 0x0080_0000, 0x3f80_0000, 0x4b80_0000,
    ];
    // Both sides of the 1e-4 and 1e16 Debug boundaries.
    for b in [0x38d1_b717u32, 0x5a0e_1bca] {
        for d in 0..4 {
            edges.extend([b - d, b + d, (b - d) | 0x8000_0000, (b + d) | 0x8000_0000]);
        }
    }
    for e in 0..=255u32 {
        for m in [0u32, 1, 0x40_0000, 0x7f_ffff, 0x12_3456] {
            edges.extend([(e << 23) | m, 0x8000_0000 | (e << 23) | m]);
        }
    }
    let total = 1_000_000 + edges.len();
    let mut differ = 0;
    for n in 0..total {
        let x = if n < edges.len() {
            edges[n]
        } else if n % 3 == 0 {
            next()
        } else {
            let r = next();
            f32::to_bits((r as i32) as f32 / (1u32 << (r % 24)) as f32)
        };
        let y = next();
        let f = f32::from_bits(x);
        let g = f32::from_bits(y);
        let len = next();
        let choice = u64::from(next()) << (next() % 33) | u64::from(x);
        let p = n % 2 == 1;
        let l = lens(p, [f, g, f32::from_bits(next()), f]);
        let lb = |i: usize| match &l {
            Lens::Orthographic { height, shift, .. } => [height.to_bits(), shift.x.to_bits(), shift.y.to_bits(), 0][i],
            Lens::Perspective { fov_y, near, shift, .. } => [fov_y.to_bits(), near.to_bits(), shift.x.to_bits(), shift.y.to_bits()][i],
            _ => unreachable!(),
        };
        let checks = [
            (k([10, 119, x, y, 0, 0, 0]), format!("min > max, or either was NaN. min = {f:?}, max = {g:?}")),
            (k([362, 111, x, 0, 0, 0, 0]), format!("orbit distance must be > 0, got {f}")),
            (k([150 + n as u32 % 5, 0, x, 0, 0, 0, 0]), {
                let i = n % 5;
                let name = ["height", "fov_y", "near", "shift.x", "shift.y"][i];
                let repair = ["a finite height > 0", "a finite fov_y in (0, pi)", "a finite near > 0", "a finite shift.x offset", "a finite shift.y offset"][i];
                format!("lens {name}={f}: use {repair}")
            }),
            (k([371, 371, choice as u32, (choice >> 32) as u32, len, 0, 0]), format!("director choice {choice} out of range ({len})")),
            (k([374, 430 + p as u32, lb(0), lb(1), lb(2), lb(3), 0]), format!("unsupported lens: {l:?}")),
        ];
        for (got, want) in checks {
            if got != want {
                differ += 1;
                if differ <= 5 {
                    eprintln!("{n} {x:#x} {y:#x}\n  K    {got}\n  Rust {want}");
                }
            }
        }
    }
    println!("{total} {differ}");
    assert_eq!(differ, 0);
}
