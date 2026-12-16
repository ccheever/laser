use std::hint::black_box;
use std::time::Instant;

mod tui_abi {
    include!("payload.rs");
}

// The adapter installer supplies the same Rust oracle as the live probe.
include!("examples/helper_probe.rs");

#[inline(never)]
fn decode(k: bool, mode: usize, rest: &[u8]) -> Parts {
    let count = rest.len();
    let plan = match mode {
        0 => count / 2,
        2 => count,
        _ => 0,
    };
    let ibc = count - plan;
    if k {
        payload(1, mode == 1, plan, ibc, rest)
    } else if mode == 1 {
        reference_kernel(rest, ibc)
    } else {
        reference_bundle(rest, plan, ibc)
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().unwrap();
    let size: usize = args.next().unwrap().parse().unwrap();
    let rounds: usize = args.next().unwrap().parse().unwrap();
    let raw: Vec<u8> = (0..size).map(|i| (i * 13 + 19) as u8).collect();
    if name == "verify" {
        for mode in 0..4 {
            assert_eq!(decode(false, mode, &raw), decode(true, mode, &raw));
        }
        check_payload(0, 0);
        return;
    }
    let k = name == "k";
    let mut checksum = 0u64;
    let start = Instant::now();
    for i in 0..rounds {
        let (a, b) = black_box(decode(k, i % 4, black_box(&raw)).unwrap());
        for v in [a, b].into_iter().flatten() {
            checksum += v.len() as u64 + v[0] as u64 + v[v.len() - 1] as u64;
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), checksum);
}
