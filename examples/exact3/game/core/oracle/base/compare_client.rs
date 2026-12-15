#[allow(dead_code)]
mod k {
    include!(env!("COMPARE_ABI"));
}

fn main() {
    let fault = std::env::var("GC_COMPARE_CONTROL").unwrap_or_default();
    for line in include_str!("compare.txt").lines() {
        let [kind, a, b, armed, _]: [u64; 5] = line.split_whitespace()
            .map(|w| w.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
        let result = if fault == "skip" {
            0
        } else {
            k::gc_eq_trace(kind.try_into().unwrap(), a, b, armed != 0).unwrap()
        };
        let observed = if fault == "replace" { result ^ 1 } else { result };
        println!("{kind} {a} {b} {armed} {observed}");
    }
}
