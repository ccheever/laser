// Feed the original and the forwarding layer exactly the same
// elapsed nanoseconds. Compare the public Rust projections too.
include!(env!("SW_METERS"));

pub fn verify() {
    macro_rules! trace {
        ($name:ident) => {{
            use crate::clock_trace::meter::time::tick;
            use crate::clock_trace::$name::*;
            use std::cell::Cell;
            thread_local! { static SEEN: Cell<usize>=const {Cell::new(0)}; }
            start();
            tick(8);
            let block = span(Part::File);
            tick(3);
            run();
            let decode = span(Part::Decode);
            tick(5);
            drop(decode);
            tick(11);
            merged_run();
            drop(block);
            tick(9);
            let times = finish();
            write::start(|k, v| SEEN.set(SEEN.get() + k.len() + v.len()));
            for file in 0..67 {
                let driver = [
                    "commit", "idle", "δ", "read", "write", "freeze", "job", "wait", "τ", "",
                ][file % 10];
                write::driver(driver);
                let file = (file as u32) * 64;
                write::begin(file, "flush", [1, 2, 3].into_iter(), u64::from(file));
                let scope = write::job(file);
                let outer = write::span(write::Cause::Log, 16);
                tick(2);
                let nested = write::job(u32::MAX);
                write::row(b"\x00", b"\x80");
                let inner = write::span(write::Cause::Read, 0);
                tick(7);
                inner.bytes(19);
                drop(nested);
                tick(3);
                drop(outer);
                drop(scope);
                if file % 3 == 0 {
                    write::driver("publish");
                    write::published(file, u64::from(file) + 101);
                }
            }
            write::driver("unused");
            let r = write::finish();
            (
                times.nanos,
                times.spans,
                times.runs,
                times.merged_runs,
                SEEN.take(),
                format!("{:?} {:?} {:?}", r.work, r.jobs, r.drivers),
            )
        }};
    }
    let reference = trace!(original);
    let joined = trace!(forwarded);
    assert_eq!(reference, joined);
}
