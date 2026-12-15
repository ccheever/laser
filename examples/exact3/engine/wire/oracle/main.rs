include!(concat!(env!("K_ABI"), "/wire.rs"));
use exact_engine_wire::*;
fn main() {
    let b = DecodeBudget::default();
    if measure(|k| {
        let mut count = 0;
        for i in 0..1_000_000usize {
            let n = black_box(i % 10000);
            let rem = black_box(i % 257);
            let ok = if k {
                ffi::wire_check(3, n as u64, rem as u64, b.max_alloc_bytes as u64)
                    .unwrap()
                    .code
                    == 0
            } else {
                b.check_alloc(n, rem).is_ok()
            };
            count += ok as u64;
        }
        count
    }) {
        return;
    }
    progress();
    let mut seed = 719u64;
    for i in 0..10000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let rem = [0, 1, 64, usize::MAX, (seed >> 32) as usize % 10000][i % 5];
        let n = [64, 4096, 1 << 30, usize::MAX, seed as usize % 500000][i / 5 % 5];
        let r = ffi::wire_check(3, n as u64, rem as u64, b.max_alloc_bytes as u64).unwrap();
        match b.check_alloc(n, rem) {
            Ok(()) => assert_eq!(r.code, 0),
            Err(e) => assert_eq!(
                (r.code, r.value, r.limit),
                (3, e.value as u64, e.limit as u64)
            ),
        }
    }
    println!("10000 allocation checks matched");
}
include!(concat!(
    env!("LANE_ROOT"),
    "/laser/examples/exact3/engine/wire/oracle/measure.rs"
));

fn progress() {
    let mut seed = 711u64;
    for preset in 0..3 {
        let mut t = match preset {
            1 => CumulativeBudget::sandboxed_widget(),
            2 => CumulativeBudget::first_party_remote(),
            _ => DecodeBudget::default().track(),
        };
        let mut ops = vec![];
        let mut expected = vec![];
        let mut bytes = 0;
        let mut depth = 0usize;
        for _ in 0..10000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let f = [1, 3, 4, 5, 6, 7][(seed >> 32) as usize % 6];
            let n = [0, 1, 64, 1024, 16385, usize::MAX, seed as usize % 2048]
                [(seed >> 24) as usize % 7];
            let rem = seed as usize % 1024;
            ops.extend([f, n as u64, rem as u64]);
            let r = match f {
                1 => t.charge_bytes(n).map(|_| bytes += n),
                3 => t.charge_alloc(n, rem),
                4 => t.charge_items(n, rem),
                5 => t.enter_depth().map(|_| depth += 1),
                6 => t.charge_string(n, rem),
                _ => {
                    t.exit_depth();
                    depth = depth.saturating_sub(1);
                    Ok(())
                }
            };
            let mut err = [0; 3];
            if let Err(e) = r {
                let id = [
                    "",
                    "max_bytes",
                    "max_text",
                    "max_alloc_bytes",
                    "max_items",
                    "max_depth",
                    "max_strings_bytes",
                ]
                .iter()
                .position(|x| *x == e.field)
                .unwrap();
                err = [id as u64, e.value as u64, e.limit as u64];
            }
            expected.extend(err);
            expected.extend(
                [
                    t.alloc_used(),
                    t.items_used(),
                    t.strings_used(),
                    bytes,
                    depth,
                ]
                .map(|x| x as u64),
            );
        }
        let mut got = vec![0; expected.len()];
        assert_eq!(ffi::wire_trace(preset, &ops, &mut got), Ok(10000));
        for (a, b) in expected.chunks(8).zip(got.chunks(8)) {
            assert_eq!(a, b)
        }
    }
    println!("30000 charge, refusal and retry snapshots matched");
}
