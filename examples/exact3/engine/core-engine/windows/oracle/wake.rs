use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::Instant;
include!(env!("CE_BINDINGS"));
use ffi::*;

fn main() {
    let count = Arc::new(AtomicUsize::new(0));
    let cb = count.clone();
    let w = WindowWaker::new(move || {
        cb.fetch_add(1, SeqCst);
    });
    if std::env::args().nth(1).is_none() {
        for action in ["wake", "wake", "close", "wake", "close", "wake"] {
            match action {
                "close" => w.close(),
                _ => w.wake(),
            }
            println!("{action} {} {}", w.is_closed(), count.load(SeqCst));
        }
        return;
    }
    let closed = WindowWaker::new(|| {});
    closed.close();
    let sample = |k: bool| {
        let start = Instant::now();
        let mut seen = 0;
        for i in 0..500_000 {
            let probe = if black_box(i & 1) == 0 { &w } else { &closed };
            let state = if k {
                ce_window_waker_is_closed(probe.closed.load(Ordering::Acquire) as u8).unwrap()
            } else {
                probe.is_closed()
            };
            seen += state as usize;
        }
        assert_eq!(seen, 250_000);
        start.elapsed().as_nanos()
    };
    println!("waker_is_closed_500k rust_ns k_ns");
    for i in 0..10 {
        let a = sample(i % 2 == 0);
        let b = sample(i % 2 != 0);
        if i % 2 == 0 {
            println!("{i} {b} {a}")
        } else {
            println!("{i} {a} {b}")
        }
    }
}
