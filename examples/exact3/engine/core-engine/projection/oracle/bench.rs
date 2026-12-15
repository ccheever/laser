mod k {
    include!("abi/projection.rs");
}
use std::{hint::black_box,time::Instant};
fn main() {
    let n = 2048usize;
    let places: Vec<u32> = (0..n).map(|i| ((i * 769) % n + 1) as u32).collect();
    let original = places.iter().map(|x| Some(*x as usize - 1)).collect::<Vec<_>>();
    let weights: Vec<_> = (0..n).map(|i| if i%7==0 {n as u64+1} else {1}).collect();
    let expected=heaviest_increasing(&original,|i|weights[i],n);
    let sample = std::env::args().nth(1).unwrap();
    let start = Instant::now();
    for _ in 0..256 {
        if sample=="rust" {
            let v=heaviest_increasing(black_box(&original),|i|weights[i],n);
            assert_eq!(black_box(&v),&expected);
        } else {
            let mut v=vec![0;n];
            assert_eq!(k::ce_projection_stays(n as u32,black_box(&places),&weights,&mut v).unwrap(),0);
            assert!(black_box(&v).iter().zip(&expected).all(|(&a,&b)|a==u8::from(b)));
        }
    }
    let elapsed=start.elapsed().as_nanos();
    // Linux resets VmHWM at exec. wait4 can include the parent's pre-exec peak.
    let rss=std::fs::read_to_string("/proc/self/status").ok()
        .and_then(|info|info.lines().find(|s|s.starts_with("VmHWM:"))?
            .split_whitespace().nth(1)?.parse::<u64>().ok()).unwrap_or(0);
    println!("{elapsed} {}",rss*1024);
}
