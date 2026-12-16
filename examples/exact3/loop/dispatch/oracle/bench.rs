use std::{hint::black_box, time::Instant};
#[allow(dead_code, unused_imports)]
mod port { include!("abi/dispatch.rs"); }
include!("shipping.rs");

fn packed(rows: &[u64], edges: &[u32], seeds: &[u32], keep: &mut [u8], stack: &mut [u32]) -> u64 {
    if keep.len() < rows.len() || stack.len() < rows.len() {return u64::MAX}
    keep[..rows.len()].fill(0);
    let mut top = 0;
    let mut visits = seeds.len() as u64;
    for &i in seeds {
        if i as usize >= rows.len() {return u64::MAX}
        if keep[i as usize] == 0 {
            keep[i as usize] = 1;
            stack[top] = i;
            top += 1;
        }
    }
    while top > 0 {
        top -= 1;
        let row = rows[stack[top] as usize];
        let (start,n) = ((row>>32) as usize, row as u32 as usize);
        if start > edges.len() || n > edges.len()-start {return u64::MAX}
        visits += n as u64 + 1;
        for &i in &edges[start..start+n] {
            if i as usize >= rows.len() {return u64::MAX}
            if keep[i as usize] == 0 {
                keep[i as usize] = 1;
                stack[top] = i;
                top += 1;
            }
        }
    }
    visits
}

fn main() {
    let after: Vec<Vec<usize>> = (0..256).map(|i| if i<32 { vec![] } else {vec![i%32]}).collect();
    let mut edges = Vec::new();
    let rows:Vec<u64> = after.iter().map(|row| {
        let span = (edges.len() as u64)<<32 | row.len() as u64;
        edges.extend(row.iter().map(|&i|i as u32));
        span
    }).collect();
    let seeds:Vec<u32> = (32..256).step_by(3).chain([32,32]).collect();
    let mut stack=vec![0;256];
    let mut keep=vec![0;256];
    let mut cost=0;
    let expected=closure(&after,seeds.iter().map(|&i|i as usize),||cost+=1);
    let mask:Vec<_>=expected.iter().map(|&b|b as u8).collect();
    println!("round,shipping_ns,packed_ns,control_ns,k_ns");
    for round in 0..24 {
        let mut samples=[0;4];
        for step in 0..4 {
            let which = (round+step)%4;
            let start=Instant::now();
            for _ in 0..5000 {
                let visits = match which {
                    0 => {
                        let mut v=0;
                        let result = closure(black_box(&after),black_box(&seeds).iter().map(|&i|i as usize),||v+=1);
                        assert_eq!(black_box(result),expected);
                        v
                    }
                    1|2 => packed(black_box(&rows),black_box(&edges),black_box(&seeds),&mut keep,&mut stack),
                    _ => port::ffi::lo_dispatch_closure(black_box(&rows),black_box(&edges),black_box(&seeds),&mut keep,&mut stack).unwrap()
                };
                assert_eq!(visits,cost);
                if which!=0 {assert_eq!(black_box(&keep),&mask)}
            }
            samples[which]=start.elapsed().as_nanos();
        }
        if round>=3 { println!("{round},{},{},{},{}",samples[0],samples[1],samples[2],samples[3]); }
    }
}
