use std::collections::BTreeSet;
mod web_k {
    include!(env!("BINDINGS"));
}
struct VersionInputs {
    values: Vec<String>,
    router: Option<usize>,
}
include!(concat!(env!("TMPDIR"), "/reference.rs"));
include!("adapter/versions.rs");

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let k = args[2] == "k";
    let n: usize = args[3].parse().unwrap();
    let inputs: [&[&str]; 4] = [
        &["s0", "s10", "s2", "s0", "s1", "bindingVersions[3]"],
        &[
            "d12(k,v,i)",
            "nav",
            "!!liveReader",
            "resources[1].version",
            "nav",
            "s2",
        ],
        &["s2"],
        &["β", "a", "A", "🐾", "navx", "na", "", "na"],
    ];
    let mut checksum = 0u64;
    let mut largest = 0;
    let mut total = 0;
    let start = std::time::Instant::now();
    for _ in 0..n {
        for (i, row) in std::hint::black_box(inputs).into_iter().enumerate() {
            let it = row.iter().map(|s| s.to_string());
            let nav = i % 2 != 0;
            let result = if k {
                finish_versions(it.collect(), nav)
            } else {
                version_reference(it.collect(), nav).unwrap()
            };
            checksum = checksum
                .wrapping_mul(31)
                .wrapping_add(result.router.map_or(0, |x| x as u64 + 1));
            for value in result.values {
                largest = largest.max(value.capacity());
                total += value.capacity();
                for b in value.bytes() {
                    checksum = checksum.wrapping_mul(31).wrapping_add(b.into());
                }
            }
        }
    }
    println!(
        "{} {checksum} {} {largest} {total}",
        start.elapsed().as_nanos(),
        n * inputs.len()
    );
}
