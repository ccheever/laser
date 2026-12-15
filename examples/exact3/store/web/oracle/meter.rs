// A deterministic host clock, supplied to the unchanged observer bodies.
pub use ::std::{cell, collections, mem};
pub mod time {
    use ::std::{cell::Cell, time::Duration};
    thread_local! { static TICK:Cell<u64>=const {Cell::new(0)}; }
    pub fn tick(n: u64) {
        TICK.set(TICK.get() + n);
    }
    #[derive(Clone, Copy)]
    pub struct Instant(u64);
    impl Instant {
        pub fn now() -> Self {
            Self(TICK.get())
        }
        pub fn elapsed(self) -> Duration {
            Self::now() - self
        }
    }
    impl ::std::ops::Sub for Instant {
        type Output = Duration;
        fn sub(self, other: Self) -> Duration {
            Duration::from_nanos(self.0 - other.0)
        }
    }
}
pub fn cases() {
    codec();
    use crate::{observe::*, space::case};
    use time::tick;
    for (i, part) in [
        Part::Other,
        Part::File,
        Part::Checksum,
        Part::Buffer,
        Part::Decode,
        Part::Index,
        Part::Merge,
        Part::Compare,
        Part::Visitor,
    ]
    .into_iter()
    .enumerate()
    {
        start();
        tick(2);
        let outer = span(part);
        tick(3);
        let nested = span(Part::Compare);
        tick(5);
        for _ in 0..i {
            run();
        }
        for _ in 0..(i / 2) {
            merged_run();
        }
        drop(nested);
        tick(7);
        drop(outer);
        tick(11);
        let reading = finish();
        case("observeread", i);
        println!("\tvar nanos: FixedArray[u64,9]=fixed_new()\n\tvar spans: FixedArray[u64,9]=fixed_new()\n\tvar totals: FixedArray[u64,2]=fixed_new()");
        for (prev, next, n, count) in [
            (0, i, 2, true),
            (i, 7, 3, true),
            (7, i, 5, false),
            (i, 0, 7, false),
            (0, 0, 11, false),
        ] {
            println!("\tif sw_observe_switch(current: {prev}, next: {next}, elapsed: {n}, count: {count}, edit nanos: nanos.as_mut_slice(), edit spans: spans.as_mut_slice())!={prev}: return false");
        }
        for j in 0..9 {
            println!(
                "\tif nanos[{j}]!={} or spans[{j}]!={}: return false",
                reading.nanos[j], reading.spans[j]
            );
        }
        for j in 0..(i + i / 2) {
            println!("\tif not sw_observe_run(edit totals: totals.as_mut_slice(), merged: {}): return false",j>=i);
        }
        println!(
            "\treturn totals[0]=={} and totals[1]=={}",
            reading.runs, reading.merged_runs
        );
    }
    for (i, cause) in [
        write::Cause::Log,
        write::Cause::Rows,
        write::Cause::Freeze,
        write::Cause::Job,
        write::Cause::Read,
        write::Cause::Write,
        write::Cause::Checksum,
        write::Cause::Sync,
        write::Cause::Slice,
        write::Cause::InlineSlice,
    ]
    .into_iter()
    .enumerate()
    {
        write::start(|_, _| {});
        let file = if i == 0 { u32::MAX } else { i as u32 };
        write::begin(file, "flush", [1, 2].into_iter(), 10);
        let active = write::job(file);
        case("observewrite", i);
        println!("\tvar w: FixedArray[u64,4]=fixed_new()\n\tif sw_observe_job(file: {file}, listed: true)!={}: return false",u64::from(file)+1);
        for (bytes, nanos) in [(7, 3), (1024, 11), (0, 1)] {
            let s = write::span(cause, 0);
            tick(nanos);
            s.bytes(bytes);
            println!("\tif not sw_observe_add(edit work: w.as_mut_slice(), bytes: {bytes}, nanos: {nanos}): return false");
        }
        let unknown = write::job(0);
        let s = write::span(cause, 999);
        tick(42);
        drop(s);
        drop(unknown);
        drop(active);
        let r = write::finish();
        let w = r.jobs[&file].work[i];
        assert_eq!(r.work[i].calls, w.calls + 1);
        println!("\treturn sw_observe_job(file: 0, listed: false)==0 and w[0]=={} and w[1]=={} and w[2]=={} and w[3]=={}",w.bytes,w.calls,w.nanos,w.max_nanos);
    }
}
fn codec() {
    use crate::{observed_format::*, space::case};
    let available = matches!(Wide::for_reads(), Wide::Instructions(_));
    for (i, n) in [1, 64, 127, 128, 129, 512, 4096].into_iter().enumerate() {
        READ_BYTES.take();
        let data = vec![42; n];
        let mut out = vec![];
        Checksum::default().extend(&mut out, &data);
        assert_eq!(out, data);
        let work = READ_BYTES.take();
        case("observecodec", i);
        println!("\treturn sw_observe_instructions(size: {n}, available: {available})=={} and not sw_observe_instructions(size: {n}, available: false)",work[2]==n);
    }
}
