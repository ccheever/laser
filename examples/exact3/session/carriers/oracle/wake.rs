use std::collections::BTreeMap;
use std::hint::black_box;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;
type Ticket = u64;
type HostWake = Arc<dyn Fn() + Send + Sync>;
struct Answer {
    key: Ticket,
}
enum Heard {
    Answered(Answer),
    WriteFailed(String),
    Ended(String),
}
#[derive(Default)]
struct Carried {
    inbox: Inbox,
}
include!("private.rs");
include!("channel.rs");

fn rust(state: u32, op: u32, signal: bool, queued: bool) -> u32 {
    let c = Carried::default();
    let called = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let seen = called.clone();
    let tell: HostWake = Arc::new(move || seen.store(true, std::sync::atomic::Ordering::Relaxed));
    {
        let mut w = c.inbox.lock();
        w.armed = state & 2 != 0;
        w.posted = state & 4 != 0;
        w.tell = (state & 1 != 0).then(|| tell.clone());
        if queued {
            w.notices.insert(0, Heard::Ended(String::new()));
        }
    }
    match op {
        0 => c.set_wake(signal.then_some(tell)),
        1 => c.begin_pump(signal),
        2 => c.arm(signal),
        _ => {
            let effect = c.inbox.lock().post(false);
            if let Some(tell) = effect {
                tell();
            }
        }
    }
    let w = c.inbox.lock();
    w.tell.is_some() as u32
        | (w.armed as u32) << 1
        | (w.posted as u32) << 2
        | if op == 0 { 8 } else { state & 8 }
        | (called.load(std::sync::atomic::Ordering::Relaxed) as u32) << 4
}

fn main() {
    if std::env::args().nth(1).is_none() {
        for state in 0..16 {
            for op in 0..4 {
                for signal in [false, true] {
                    if op == 3 && signal {
                        continue;
                    }
                    for queued in [false, true] {
                        let expected = rust(state, op, signal, queued);
                        println!("{state} {op} {signal} {queued} {expected}");
                    }
                }
            }
        }
        return;
    }
    let mut w = Wake {
        tell: Some(Arc::new(|| {})),
        ..Wake::default()
    };
    println!("wake rearm pairs, ns per 500000 iterations, Rust then K");
    println!(
        "Rust Wake {} bytes, K flags {} bytes (excludes host callback and queue)",
        size_of::<Wake>(),
        size_of::<u32>()
    );
    for i in 0..7 {
        let mut pair = [0; 2];
        for j in 0..2 {
            let which = (i + j) % 2;
            let t = Instant::now();
            let mut count = 0;
            let mut flags = 1;
            for k in 0..500000 {
                let ready = black_box(k % 3 == 1);
                if which == 0 {
                    w.armed = false;
                    w.posted = false;
                    w.armed = true;
                    if let Some(tell) = w.post(ready) {
                        black_box(tell)();
                        count += 1;
                    }
                } else {
                    flags = ses_carrier_wake(flags, 1, true, false).unwrap();
                    flags = ses_carrier_wake(flags, 2, ready, false).unwrap();
                    if flags & 16 != 0 {
                        black_box(w.tell.clone().unwrap())();
                        count += 1;
                    }
                }
            }
            pair[which] = t.elapsed().as_nanos();
            assert_eq!(count, 166667);
        }
        println!("{} {}", pair[0], pair[1]);
    }
}
