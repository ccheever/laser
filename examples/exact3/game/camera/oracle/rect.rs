use exact_game_camera::safe_rect;
use exact_game_core::{Insets, Size};

fn emit(s: Size, i: Insets) {
    let a = [s.width, s.height, i.top, i.right, i.bottom, i.left];
    let mut result = a.map(f32::to_bits);
    let status = match std::panic::catch_unwind(|| safe_rect(s, i)) {
        Ok(r) => {
            result[..4].copy_from_slice(&[r.x, r.y, r.width, r.height].map(f32::to_bits));
            0
        }
        Err(e) => {
            use exact_game_core::data::refusal::{Argument, Refusal};
            if let Some(r) = e.downcast_ref::<Refusal>() {
                eprintln!("{r:?}");
                return emit_row(a, result, if r.arguments[0] == Argument::Text("view size") { 1 } else { 2 });
            }
            let text = e.downcast_ref::<String>().unwrap();
            eprintln!("{text}");
            if text.starts_with("view size") {
                1
            } else {
                assert!(text.starts_with("safe insets"));
                2
            }
        }
    };
    emit_row(a, result, status)
}
fn emit_row(a: [f32; 6], result: [u32; 6], status: u32) {
    for x in a.map(f32::to_bits).into_iter().chain(result) {
        print!("{x} ");
    }
    println!("{status}");
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for (s, i) in include!(env!("VIEWS")) {
        emit(s, i);
    }
    emit(
        Size {
            width: -1.,
            height: 0.,
        },
        Insets {
            left: f32::NAN,
            top: 0.,
            bottom: 0.,
            right: 0.,
        },
    );
    // Width and height after a clamp must be positive zero. The origin
    // preserves the sign of the inset supplied by the caller.
    for mask in 0u32..64 {
        let [width, height, top, right, bottom, left] =
            [0, 1, 2, 3, 4, 5].map(|i| f32::from_bits(((mask >> i) & 1u32) << 31));
        emit(
            Size { width, height },
            Insets {
                top,
                right,
                bottom,
                left,
            },
        );
    }
    let mut seed = 41u32;
    for _ in 0..32 {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16384.0
        };
        emit(
            Size {
                width: next(),
                height: next(),
            },
            Insets {
                left: next(),
                top: next(),
                bottom: next(),
                right: next(),
            },
        );
    }
    for j in 0..6 {
        for v in [
            0.,
            -0.,
            -1.,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::MAX,
        ] {
            let mut a = [2., 2., 1., 1., 1., 1.];
            a[j] = v;
            emit(
                Size {
                    width: a[0],
                    height: a[1],
                },
                Insets {
                    top: a[2],
                    right: a[3],
                    bottom: a[4],
                    left: a[5],
                },
            );
        }
    }
}
