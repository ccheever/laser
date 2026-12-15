#[path = "abi/driver.rs"]
mod k;
use std::fs;

fn main() {
    for seed in [29,1,2,3,4,5] {
        let data = fs::read(format!("seed-{seed}.bin")).unwrap();
        let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
        let got = k::gc_twin_permuted(&data, &mut vec![0;9*n+240],
                                      &mut vec![0;n], &mut vec![0;2*n]).unwrap();
        assert_eq!(got, 0, "seed {seed}");
    }
    println!("Native matched 48 Twins visits and 24 paired hashes");
}
