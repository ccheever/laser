// Each successful dispatch is compared with a Rust vector. The negative
// build returns before entering K and must lose at least one row per op.
mod bridge {
    include!("bridge.rs");
}
include!("decode.rs");
fn main() {
    #[cfg(bridge_checks)]
    {
        bridge::check_limits();
        for len in [4095, 4096, 4097, 32768] {
            let s = format!("\"{}\"", "x".repeat(len - 2));
            assert_eq!(bridge::emit(67, &[], &[&s]), format!("S{s}"));
            assert_eq!(bridge::emit(67, &[], &[&format!("{s}x")]), "X");
        }
        // Cross the actual switch and a fragment boundary, with a NUL
        // handle embedded in the payload. Expansion must be single pass.
        let mut name = "x".repeat(1024 * 1024 - 2);
        name.push_str("-->");
        name.push_str(&"y".repeat(15 * 1024 * 1024));
        let value = "v\x000\x00";
        let answer = bridge::emit(26, &[1, 1, 1], &[&name, value]);
        let quoted = answer
            .strip_prefix("Ffinite(v\x000\x00,\"")
            .unwrap()
            .strip_suffix("\")")
            .unwrap();
        assert_eq!(quoted.len(), name.len() + 5);
        assert!(quoted.starts_with(&name[..1024 * 1024]));
        assert!(quoted[1024 * 1024..].starts_with("\\u003e"));
        assert!(quoted.ends_with(&name[1024 * 1024 + 1..]));
    }
    let mut missed = std::collections::BTreeSet::new();
    let mut ops = std::collections::BTreeSet::new();
    for line in include_str!("vectors.tsv").lines() {
        let row = line.split('\t').collect::<Vec<_>>();
        let op = row[0].parse::<u32>().unwrap();
        let store = bytes(row[3]);
        let ends = nums(row[2]);
        let fields = ends
            .windows(2)
            .map(|p| &store[p[0] as usize..p[1] as usize])
            .collect::<Vec<_>>();
        #[cfg(bridge_checks)]
        if matches!(op, 1 | 2 | 3 | 10 | 20..=23 | 26 | 46 | 68..=70) {
            assert_eq!(
                bridge::referenced(op, &nums(row[1]), &fields, 4),
                bytes(row[4]),
                "indirect op {op}"
            );
        }
        #[cfg(bridge_checks)]
        if matches!(op, 10 | 21 | 23 | 28) {
            assert_eq!(
                bridge::paged(op, &nums(row[1]), &fields, 2),
                bytes(row[4]),
                "paged op {op}"
            );
        }
        ops.insert(op);
        if bridge::emit(op, &nums(row[1]), &fields) != bytes(row[4]) {
            missed.insert(op);
        }
    }
    println!("{} {}", ops.len(), missed.len());
    if !missed.is_empty() {
        std::process::exit(1)
    }
}
