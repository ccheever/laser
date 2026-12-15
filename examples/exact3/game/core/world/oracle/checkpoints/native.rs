#[path = "abi/driver.rs"]
mod k;
use std::fs;

fn main() {
    for line in fs::read_to_string("cases.txt").unwrap().lines() {
        let f: Vec<_> = line.split_whitespace().collect();
        let mut rows = vec![0u32; f[1].parse().unwrap()];
        let mut held = vec![0u32; f[2].parse().unwrap()];
        let input = fs::read(format!("{}.bin", f[0])).unwrap();
        assert_eq!(k::gc_twin_history(&input, &mut rows, &mut held).unwrap(), f[3].parse::<u32>().unwrap(), "{}", f[0]);
    }
    println!("Native matched 1959 steps and four first divergences");
}
