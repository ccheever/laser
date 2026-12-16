// Run this binary once per entry. A substituted Rust answer is equal by
// construction, so value comparison alone cannot reject this fault.
mod bridge {
    include!("bridge.rs");
}
include!("decode.rs");
fn main() {
    let fault: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for line in include_str!("vectors.tsv").lines() {
        let row: Vec<_> = line.split('\t').collect();
        let op = row[0].parse().unwrap();
        if !seen.insert(op) {
            continue;
        }
        let store = bytes(row[3]);
        let fields: Vec<_> = nums(row[2])
            .windows(2)
            .map(|p| &store[p[0] as usize..p[1] as usize])
            .collect();
        let answer = bridge::observed_emit(op, &nums(row[1]), &fields);
        let stock = bytes(row[4]);
        let actual = if op == fault {
            stock.clone()
        } else {
            answer.into_string()
        };
        assert_eq!(actual, stock);
    }
    if !bridge::all_used(&seen) {
        std::process::exit(3);
    }
}
