mod k {
    include!("abi/projection.rs");
}
use std::{hint::black_box,time::Instant};
fn main() {
    let sample = std::env::args().nth(1).unwrap();
    if let Some(size) = std::env::args().nth(2) {
        let n: u32 = size.parse().unwrap();
        let updates=(0..n).rev().collect::<Vec<_>>();
        let start=Instant::now();
        let order=if sample=="rust" {
            let mut v=(0..n).collect::<Vec<_>>();
            v.sort_unstable_by_key(|&i|black_box(&updates)[i as usize]);
            v
        } else {
            let mut v=vec![0;n as usize];
            assert_eq!(k::ce_projection_change(black_box(&updates),&[],&[],&[],0,&mut v).unwrap(),0);
            v
        };
        let elapsed=start.elapsed().as_nanos();
        assert!(order.into_iter().eq((0..n).rev()));
        report(elapsed);
        return;
    }
    let n = 2048usize;
    let places: Vec<u32> = (0..n).map(|i| ((i * 769) % n + 1) as u32).collect();
    let original = places.iter().map(|x| Some(*x as usize - 1)).collect::<Vec<_>>();
    let weights: Vec<_> = (0..n).map(|i| if i%7==0 {n as u64+1} else {1}).collect();
    let expected=heaviest_increasing(&original,|i|weights[i],n);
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
    report(elapsed);
}
fn report(elapsed:u128) {
    // Linux resets VmHWM at exec. wait4 can include the parent's pre-exec peak.
    let rss=std::fs::read_to_string("/proc/self/status").ok()
        .and_then(|info|info.lines().find(|s|s.starts_with("VmHWM:"))?
            .split_whitespace().nth(1)?.parse::<u64>().ok()).unwrap_or(0);
    println!("{elapsed} {}",rss*1024);
}
