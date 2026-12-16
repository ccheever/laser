// The same counter bridge used by the renderer, compared with source
// fragments in original.rs under all four combinations of rustc flags.
include!(concat!(env!("OUT_DIR"), "/arithmetic.rs"));
mod k {
    #![allow(dead_code)]
    include!(concat!(env!("OUT_DIR"), "/joined-abi/joined.rs"));
}
include!("adapter/publish.rs");

fn outcome<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| {
        e.downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| e.downcast_ref::<String>().cloned())
            .unwrap()
    })
}
fn compare(start: [u64; 4], bytes: u64, write: bool, payload: bool) {
    let [mut a, mut b, mut c, ext] = start;
    let mut flag = ext != 0;
    let mut stock = State {
        counters: Counters {
            bytes_uploaded: a,
            payloads_written: b,
        },
        gpu: Gpu { external: flag },
        epoch: c,
    };
    let expected = outcome(|| {
        if write {
            stock.publish(bytes, payload)
        } else {
            stock.epoch += 1
        }
    });
    let got =
        outcome(|| publish_counters(&mut a, &mut b, &mut c, &mut flag, bytes, write, payload));
    assert_eq!(expected, got);
    assert_eq!(
        (
            stock.counters.bytes_uploaded,
            stock.counters.payloads_written,
            stock.epoch,
            stock.gpu.external
        ),
        (a, b, c, flag)
    );
}
fn plan(stride: u64, vertices: u32, indices: u32) {
    let expected = outcome(|| capacity(stride, vertices, indices));
    let got = outcome(|| asset_capacity(stride, vertices, indices));
    assert_eq!(
        expected,
        got.as_ref().map(|p| p.vertices).map_err(Clone::clone)
    );
    if let Ok(p) = got {
        assert_eq!(
            p.indices,
            if p.vertices <= u32::MAX as u64 {
                indices * 4
            } else {
                0
            }
        );
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut count = 0;
    for mask in 0u32..64 {
        let bit = |i: u32| mask & (1 << i) != 0;
        for n in [0, 1, 2, u64::MAX] {
            compare(
                [
                    if bit(0) { u64::MAX - 1 } else { 0 },
                    if bit(1) { u64::MAX } else { 0 },
                    if bit(2) { u64::MAX } else { 1 },
                    bit(3) as u64,
                ],
                n,
                bit(4),
                bit(5),
            );
            count += 1;
        }
    }
    for stride in [0, 1, u32::MAX as u64, 1 << 63, (1 << 63) + 1, u64::MAX] {
        for v in [0, 1, 2, u32::MAX] {
            for i in [0, 1, 0x3fffffff, 0x40000000] {
                plan(stride, v, i);
                count += 1;
            }
        }
        let widths = [stride, 4, 8, 12, 16];
        let expected = outcome(|| widths.iter().copied().sum::<u64>());
        let got = outcome(|| {
            let mut s = [0];
            for w in widths.chunks(2) {
                add_widths(&mut s, w)
            }
            s[0]
        });
        assert_eq!(expected, got);
        count += 1;
    }
    let generated = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed = 83125u64;
    for i in 0..generated {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let hi = seed >> 32;
        let mask = if i & 1 != 0 { 0xffffff } else { u32::MAX };
        plan((seed % 64) * 4, (hi as u32) & mask, (seed as u32) & mask);
        compare(
            [hi, i as u64, seed >> 1, hi & 1],
            seed >> 2,
            i & 2 != 0,
            i & 4 != 0,
        );
    }
    println!("{count} {generated}");
}
