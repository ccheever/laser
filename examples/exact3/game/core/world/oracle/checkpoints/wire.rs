#[path = "wire_abi/wire.rs"]
mod k;
use std::fs;

fn main() {
    let mut values = vec![0u8; 100000];
    let mut dst = vec![0u8; 100000];
    let mut checked = 0usize;
    let mut bytes = 0usize;
    for (duration, n) in [(8, 1), (600, 1), (600, 513), (600, 1600)] {
        let mut rows = vec![0u32; n as usize * 9 + 240];
        for tick in [duration/2, duration] {
            for compact in [false, true] {
                let name = format!("save-{duration}-{n}-{tick}{}", if compact { "" } else { ".raw" });
                let want = fs::read(&name).unwrap();
                let result = k::gc_twin_export(n, tick, compact, &mut rows, &mut values, &mut dst).unwrap();
                assert_eq!(result.status, 0, "{name} {result:?}");
                let got = &dst[..result.length as usize];
                if got != want {
                    fs::write(format!("{name}.actual"), got).unwrap();
                    let at = got.iter().zip(&want).position(|(a,b)| a!=b).unwrap_or(got.len().min(want.len()));
                    panic!("{name} native length {} Rust length {} first difference {at}", got.len(), want.len());
                }
                checked += 1;
                bytes += got.len();
            }
        }
    }
    println!("Native matched {checked} saves and {bytes} bytes");
}
