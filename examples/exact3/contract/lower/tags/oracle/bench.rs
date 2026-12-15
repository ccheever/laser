use contract_lower::tags;
use std::hint::black_box;
use std::time::Instant;
mod k {
    include!(concat!(env!("K_ABI"), "/catalog.rs"));
}

fn rust(name: &str, dst: &mut [u8]) -> usize {
    let Some(tag) = tags::tag(name) else { return 0 };
    dst[0] = tag.node_type as u8;
    dst[1..3].copy_from_slice(
        &tag.positional
            .map(|p| p as u16)
            .unwrap_or(u16::MAX)
            .to_le_bytes(),
    );
    dst[3] = tag.fixed_styles.len() as u8;
    dst[4] = tag.fixed_props.len() as u8;
    let mut n = 5;
    for &(id, value) in tag.fixed_styles {
        dst[n] = id as u8;
        dst[n + 1] = value.len() as u8;
        dst[n + 2..n + 2 + value.len()].copy_from_slice(value.as_bytes());
        n += 2 + value.len();
    }
    for &(id, value) in tag.fixed_props {
        dst[n..n + 2].copy_from_slice(&(id as u16).to_le_bytes());
        dst[n + 2] = value.len() as u8;
        dst[n + 3..n + 3 + value.len()].copy_from_slice(value.as_bytes());
        n += 3 + value.len();
    }
    n
}

fn laser(name: &str, dst: &mut [u8]) -> usize {
    let index = k::cl_tags_tag(name.as_bytes()).unwrap();
    if index == u32::MAX {
        return 0;
    }
    k::cl_tags_entry(index, dst).unwrap() as usize
}

fn timed(names: &[String], lookup: fn(&str, &mut [u8]) -> usize) -> (u128, u64) {
    let lookup = black_box(lookup);
    let mut dst = [0; 512];
    let mut h = 0u64;
    let start = Instant::now();
    for _ in 0..1024 {
        for name in names {
            let n = lookup(black_box(name), &mut dst);
            h = h.rotate_left(7) ^ n as u64;
            for &b in &dst[..n] {
                h = h.wrapping_mul(257).wrapping_add(b as u64);
            }
        }
    }
    (start.elapsed().as_nanos(), h)
}

fn main() {
    let names = include_str!("keys.tsv")
        .lines()
        .filter_map(|s| s.strip_prefix("tag\t"))
        .flat_map(|s| [s.to_owned(), format!("{s}#")])
        .collect::<Vec<_>>();
    assert_eq!(names.len(), 192);
    for name in &names {
        let mut a = [0; 512];
        let mut b = [0; 512];
        assert_eq!(rust(name, &mut a), laser(name, &mut b));
        assert_eq!(a, b);
    }
    println!("workload,pair,rust_ns,candidate_ns,checksum");
    for (label, candidate) in [
        ("tags", laser as fn(&str, &mut [u8]) -> usize),
        ("rust_control", rust),
    ] {
        for i in 0..12 {
            let (a, b) = if i % 2 == 0 {
                (timed(&names, rust), timed(&names, candidate))
            } else {
                let b = timed(&names, candidate);
                (timed(&names, rust), b)
            };
            assert_eq!(a.1, b.1);
            println!("{label},{i},{},{},{}", a.0, b.0, a.1);
        }
    }
}
