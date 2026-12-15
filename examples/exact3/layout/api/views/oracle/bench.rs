use exact_layout::*;
use std::hint::black_box;
use std::time::Instant;
#[allow(dead_code)]
#[path = "adapter/wire.rs"]
mod wire;
use wire::*;

fn query(b: &BoxStyle, size: LayoutSize, k: bool) -> LayoutRect {
    if k {
        let s = styled(9, b, &[raw(size.width), raw(size.height)]);
        let mut d = [0; 9];
        assert_eq!(views_k::la_views_scroll(&s, &mut d).unwrap(), 4);
        unrect(&d)
    } else {
        b.scrollport(size)
    }
}
fn sample(cases: &[(BoxStyle, LayoutSize)], k: bool) -> (u128, u64) {
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..2048 {
        for (b, s) in cases {
            let r = black_box(query(black_box(b), black_box(*s), k));
            for x in rect(r) {
                checksum = checksum.rotate_left(7).wrapping_add(x as u64);
            }
        }
    }
    (start.elapsed().as_nanos(), checksum)
}
fn main() {
    let cases: Vec<_> = (0..128)
        .map(|i| {
            let b = BoxStyle {
                border: unsides(&[1, 2, 3, 4]),
                scrollbar_gutter: unsides(&[9, i * 2, 0xfffffff0, 5]),
                overflow: [overflow(i % 5), overflow((i / 5) % 5)],
                ..Default::default()
            };
            (
                b,
                LayoutSize {
                    width: unit(i * 3),
                    height: unit(127 - i),
                },
            )
        })
        .collect();
    if let Some(mode) = std::env::args().nth(1) {
        println!("{mode} {:?}", sample(&cases, mode == "k"));
        return;
    }
    for (b, s) in &cases {
        assert_eq!(query(b, *s, false), query(b, *s, true));
    }
    let mut rows = Vec::new();
    for i in 0..13 {
        let first = i % 2 == 1;
        let a = sample(&cases, first);
        let b = sample(&cases, !first);
        assert_eq!(a.1, b.1);
        let (r, k) = if first { (b, a) } else { (a, b) };
        if i >= 2 {
            rows.push((i - 2, r.0, k.0, r.1));
        }
    }
    println!("pair,rust_ns,k_ns,checksum");
    for (i, r, k, hash) in rows {
        println!("{i},{r},{k},{hash}");
    }
}
