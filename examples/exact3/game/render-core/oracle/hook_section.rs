// Deadline selection on sixteen slots. The original list, K links and
// optimized Rust links visit the same dynamic producer implementation.
#![allow(dead_code)]
use std::{hint::black_box, mem::size_of, time::Instant};
mod k {
    include!(concat!(env!("OUT_DIR"), "/joined-abi/joined.rs"));
}
trait Producer {
    fn until(&self, view: u32) -> Option<u64>;
}
struct Probe(u32);
impl Producer for Probe {
    fn until(&self, view: u32) -> Option<u64> {
        (view & 15 == self.0).then_some(5)
    }
}
type Deadline = fn(&dyn Producer, u32) -> Option<u64>;
fn run<const ARM: usize>() -> (u128, u64) {
    let slots: Vec<Box<dyn Producer>> = (0..16)
        .map(|i| Box::new(Probe(i)) as Box<dyn Producer>)
        .collect();
    let mut stock = Vec::<(usize, Deadline)>::new();
    let mut calls = [k::RcProducerCalls::default(); 16];
    let mut list = k::RcDeadlines::default();
    for i in 0..16 {
        if i % 2 == 0 {
            continue;
        }
        stock.push((i, |p, v| p.until(v)));
        assert!(k::rc_hook_install(&mut calls[i], 0).unwrap());
        let previous = k::rc_deadline_admit(&mut list, calls[i], i as u32).unwrap();
        if previous != 0 {
            assert!(k::rc_deadline_link(&mut calls[(previous - 1) as usize], list).unwrap())
        }
    }
    let stock = black_box(stock);
    let mut digest = 0u64;
    let start = Instant::now();
    for i in 0..65536u32 {
        let view = black_box(i);
        let paused = black_box(i & 63 == 63);
        let tick = black_box(u64::from((i >> 4) & 7));
        let ready = if ARM == 0 {
            !paused
                && stock.iter().any(|&(producer, deadline)| {
                    deadline(&*slots[producer], view).is_some_and(|end| tick <= end)
                })
        } else {
            let mut next = if ARM == 1 {
                k::rc_deadline_first(list, paused, false, false).unwrap()
            } else if paused {
                0
            } else {
                list.first
            };
            loop {
                match next {
                    0 => break false,
                    u64::MAX => break true,
                    n => {
                        let index = (n - 1) as usize;
                        let end = slots[index].until(view);
                        let row = calls[index];
                        next = if ARM == 1 {
                            k::rc_deadline_resume(row, tick, end.is_some(), end.unwrap_or(0))
                                .unwrap()
                        } else if end.is_some_and(|v| tick <= v) {
                            u64::MAX
                        } else {
                            row.next
                        };
                    }
                }
            }
        };
        digest = digest.wrapping_mul(1099511628211) ^ u64::from(ready);
    }
    (start.elapsed().as_nanos(), digest)
}
fn main() {
    eprintln!(
        "K session {} slot {} Rust Vec {} hook pair {} subscriber {}",
        size_of::<k::RcDeadlines>(),
        size_of::<k::RcProducerCalls>(),
        size_of::<Vec<(usize, Deadline)>>(),
        size_of::<[Option<Deadline>; 2]>(),
        size_of::<(usize, Deadline)>()
    );
    let mut expected = None;
    println!("round,first,stock_ns,k_ns,equivalent_ns,digest");
    for i in 0..24 {
        let mut times = [0; 3];
        for off in 0..3 {
            let j = (i + off) % 3;
            let (t, d) = match j {
                0 => run::<0>(),
                1 => run::<1>(),
                _ => run::<2>(),
            };
            assert_eq!(d, *expected.get_or_insert(d));
            times[j] = t;
        }
        if i >= 3 {
            println!(
                "{},{},{},{},{},{}",
                i - 3,
                i % 3,
                times[0],
                times[1],
                times[2],
                expected.unwrap()
            );
        }
    }
}
