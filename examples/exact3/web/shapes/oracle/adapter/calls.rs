// Each successful dispatch is compared with a Rust vector. The negative
// build returns before entering K and must lose at least one row per op.
mod bridge {
    include!("bridge.rs");
}
include!("decode.rs");
fn main() {
    #[cfg(bridge_checks)] bridge::check_limits();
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
        if matches!(op,1|2|3|10|20..=23|26) {
            assert_eq!(bridge::referenced(op, &nums(row[1]), &fields, 4),bytes(row[4]),"indirect op {op}");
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
