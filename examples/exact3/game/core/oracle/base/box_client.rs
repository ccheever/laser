#[allow(dead_code)]
mod k {
    include!(env!("BOX_ABI"));
}

fn main() {
    let fault = std::env::var("GC_BOX_CONTROL").unwrap_or_default();
    for line in include_str!("boxes.txt").lines() {
        let [kind, n, serial, _]: [u32; 4] = line.split_whitespace()
            .map(|w| w.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
        let code = if fault == "skip" {
            0
        } else {
            k::gc_box_trace(kind, n, serial).unwrap()
        };
        let observed = if fault == "replace" { code ^ 1 } else { code };
        println!("{kind} {n} {serial} {observed}");
    }
}
