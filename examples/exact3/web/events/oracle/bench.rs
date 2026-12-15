use std::hint::black_box;
use std::time::Instant;
mod k {
    include!("webevents.rs");
}
include!("disposition.rs");

#[inline(never)]
fn shipping(kind: EventKind) -> u32 {
    match disposition(kind) {
        Disposition::Lowered(r) => {
            1 + 2 * r.inline as u32 + ((r.carried as u32) << 8) + ((r.attachment as u32) << 16)
        }
        Disposition::Refused(_) => 0,
    }
}

fn time(k_path: bool) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0u64;
    for _ in 0..20000 {
        for &event in black_box(&EVENTS) {
            let result = if k_path {
                k::web_events_lower(black_box(event) as u32, 1).unwrap()
            } else {
                shipping(black_box(event))
            };
            sum += black_box(result) as u64;
        }
    }
    (start.elapsed().as_nanos(), sum)
}

fn main() {
    for &e in &EVENTS {
        assert_eq!(shipping(e), k::web_events_lower(e as u32, 1).unwrap());
    }
    for i in 0..18 {
        let (a, x) = time(i % 2 == 0);
        let (b, y) = time(i % 2 != 0);
        let (c, z) = time(false);
        assert_eq!((x, y), (z, z));
        let (rust, k) = if i % 2 == 0 { (b, a) } else { (a, b) };
        if i >= 3 {
            println!("{rust} {k} {c} {z}");
        }
    }
}
