use exact_origin_state::time::WallTime;
use std::{hint::black_box, time::Instant};
mod k {
    include!(concat!(env!("S"), "/time/time.rs"));
}
fn main() {
    let data: Vec<_> = include_str!("wall.txt")
        .lines()
        .map(|line| {
            let mut v = line.split_whitespace().map(|s| s.parse::<u64>().unwrap());
            (v.next().unwrap(), v.next().unwrap(), v.next().unwrap())
        })
        .collect();
    let expected = data.iter().map(|x| x.2).sum::<u64>() * 10000;
    println!("pair,rust_ns,k_ns,accepted");
    for i in 0..11 {
        let mut times = [0; 2];
        for j in [i % 2, 1 - i % 2] {
            let start = Instant::now();
            let mut n = 0;
            for _ in 0..10000 {
                for &(a, b, _) in black_box(&data) {
                    let ok = if j == 0 {
                        WallTime {
                            epoch_at_zero: f64::from_bits(a),
                            utc_offset: f64::from_bits(b),
                        }
                        .validate()
                        .is_ok()
                    } else {
                        k::os_wall(a, b).unwrap()
                    };
                    n += ok as u64;
                }
            }
            times[j] = start.elapsed().as_nanos();
            assert_eq!(n, expected);
        }
        println!("{i},{},{},{expected}", times[0], times[1]);
    }
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    println!(
        "# {}",
        status.lines().find(|l| l.starts_with("VmHWM")).unwrap()
    );
}
