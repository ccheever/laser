#[path = "dense_abi/driver.rs"]
mod k;
use std::fs;

fn main() {
    let (mut layouts, mut ticks, mut digests) = (0, 0, 0);
    for line in fs::read_to_string("dense.txt").unwrap().lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        match fields[0] {
            "layout" => {
                let input = fs::read(format!("dense-{layouts}.bin")).unwrap();
                assert_eq!(k::gc_twin_trace(&input).unwrap(), 0, "layout {layouts}");
                layouts += 1;
                ticks += fields[4].parse::<u32>().unwrap();
            }
            "digest" => {
                let steps = fields[1].parse().unwrap();
                let hash: u64 = fields[2].parse().unwrap();
                assert_eq!(k::gc_dense_digest(steps).unwrap(), hash);
                digests += 1;
            }
            _ => (),
        }
    }
    assert_eq!((layouts, ticks, digests), (21, 1912, 6));
    println!("Native matched 21 initial worlds, 1912 steps and 6 dense digests");
}
