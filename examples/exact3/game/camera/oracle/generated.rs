// Random finite magnitudes plus explicit special cases. Keep finite bits and
// zero signs, collapse only NaN output payloads, and compare panic strings.
use exact_game_core::{math::Vec3, Insets, Size};

fn outcome(call: impl FnOnce() -> [f32; 4] + std::panic::UnwindSafe) -> Result<[u32; 4], String> {
    std::panic::catch_unwind(call)
        .map(|r| {
            r.map(|x| {
                if x.is_nan() {
                    f32::NAN.to_bits()
                } else {
                    x.to_bits()
                }
            })
        })
        .map_err(|p| {
            p.downcast_ref::<String>()
                .cloned()
                .unwrap_or_else(|| p.downcast_ref::<&str>().unwrap().to_string())
        })
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut seed = 0x4ca3271du32;
    let mut rows = 0;
    let mut rect_errors = 0;
    let mut look_errors = 0;
    let edges = [
        0.0,
        -0.0,
        f32::from_bits(1),
        f32::MIN_POSITIVE,
        1.0,
        2.0,
        f32::MAX,
        -f32::from_bits(1),
    ];
    for n in 0usize..1_000_000 + edges.len().pow(6) {
        let v = [(); 6].map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            // Mix ordinary coordinates with arbitrary finite exponents.
            if n % 8 == 0 {
                f32::from_bits(seed & 0xff7fffff)
            } else {
                (seed as i32) as f32 / 1048576.0
            }
        });
        let mut a = v.map(f32::abs);
        if n % 256 == 0 {
            a[(n / 256) % 6] = [-0., -1., f32::INFINITY, f32::NAN][(n / 1536) % 4];
        }
        // Include the Cartesian product. Varying one signed zero among
        // nonzero insets misses the sign of a clamped, empty dimension.
        if n >= 1_000_000 {
            a = std::array::from_fn(|i| edges[((n - 1_000_000) >> (i * 3)) & 7]);
        }
        let size = Size {
            width: a[0],
            height: a[1],
        };
        let insets = Insets {
            top: a[2],
            right: a[3],
            bottom: a[4],
            left: a[5],
        };
        let rect = |f: fn(Size, Insets) -> exact_game_core::Rect| {
            outcome(|| {
                let r = f(size, insets);
                [r.x, r.y, r.width, r.height]
            })
        };
        let expected = rect(stock::safe_rect);
        let got = rect(adapter::safe_rect);
        if expected != got {
            eprintln!(
                "safe_rect {n} {:x?} {expected:?} {got:?}",
                a.map(f32::to_bits)
            );
            std::process::exit(1)
        }
        rect_errors += usize::from(expected.is_err());
        let v = if n >= 1_000_000 { a } else { v };
        let d = Vec3::new(v[0], v[1], v[2]);
        let up = match n % 1024 {
            _ if n >= 1_000_000 => Vec3::new(v[3], v[4], v[5]),
            1 => d,
            2 => Vec3::ZERO,
            3 => Vec3::new(0., f32::NAN, 1.),
            _ => Vec3::new(v[3], v[4], v[5]),
        };
        let look = |f: fn(Vec3, Vec3) -> exact_game_core::math::Quat| {
            outcome(|| {
                let q = f(d, up);
                [q.x, q.y, q.z, q.w]
            })
        };
        let expected = look(stock::look_rotation);
        let got = look(adapter::look_rotation);
        if expected != got {
            eprintln!(
                "look_rotation {n} {:x?} {expected:?} {got:?}",
                [d.x, d.y, d.z, up.x, up.y, up.z].map(f32::to_bits)
            );
            std::process::exit(1)
        }
        look_errors += usize::from(expected.is_err());
        rows += 1;
    }
    println!("{rows} {rect_errors} {look_errors}");
}
