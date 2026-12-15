#[path = "adapter/tag.rs"]
mod adapter;
include!(env!("PRIVATE_TAG"));
use std::hint::black_box;
use std::time::Instant;

fn batch(tags: &[&str], f: fn(&str) -> bool) -> (u32, u128) {
    let start = Instant::now();
    let mut count = 0;
    for _ in 0..2000 {
        for s in tags {
            count += black_box(f(black_box(s))) as u32;
        }
    }
    (count, start.elapsed().as_nanos())
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        let tags = include_str!("tags.tsv")
            .lines()
            .map(|s| s.split_once('\t').unwrap().0)
            .collect::<Vec<_>>();
        let r = || batch(&tags, valid_custom_element_tag);
        let k = || batch(&tags, adapter::valid_custom_element_tag);
        for i in 0..11 {
            let (a, b) = if i % 2 == 0 {
                (r(), k())
            } else {
                let b = k();
                (r(), b)
            };
            let c = r();
            assert_eq!(a.0, b.0);
            assert_eq!(a.0, c.0);
            println!("{} {} {} {}", a.0, a.1, b.1, c.1);
        }
        return;
    }
    let mut seed = 1212u32;
    let mut tag = String::with_capacity(48);
    for i in 0..1_000_000 {
        tag.clear();
        for j in 0..i % 48 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            tag.push(match (i % 4, j) {
                (0, _) => char::from((seed >> 24) as u8),
                (_, 1) => '-',
                (1, _) => char::from((seed >> 25) as u8),
                _ => char::from(b'a' + (seed % 26) as u8),
            });
        }
        assert_eq!(
            valid_custom_element_tag(&tag),
            adapter::valid_custom_element_tag(&tag),
            "{tag:?}"
        );
    }
    println!("1000000");
}
