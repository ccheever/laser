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
    multipart();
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
        println!("\tvar clock: FixedArray[u64,21]=fixed_new()");
        println!("\tif sw_clock_run(edit clock: clock.as_mut_slice(), merged: true): return false");
        println!("\tif not sw_clock_begin(edit clock: clock.as_mut_slice()): return false");
        println!("\tif sw_clock_begin(edit clock: clock.as_mut_slice()): return false");
        for (prev, next, n, count) in [
            (1, i + 1, 2, true),
            (i + 1, 8, 3, true),
            (8, i + 1, 5, false),
            (i + 1, 1, 7, false),
        ] {
            println!("\tif sw_clock_move(edit clock: clock.as_mut_slice(), next: {next}, elapsed: {n}, count: {count})!={prev}: return false");
        }
        for j in 0..(i + i / 2) {
            println!(
                "\tif not sw_clock_run(edit clock: clock.as_mut_slice(), merged: {}): return false",
                j >= i
            );
        }
        println!("\tif sw_clock_move(edit clock: clock.as_mut_slice(), next: 0, elapsed: 11, count: false)!=1: return false");
        for j in 0..9 {
            println!(
                "\tif clock[{j}]!={} or clock[{}]!={}: return false",
                reading.nanos[j],
                9 + j,
                reading.spans[j]
            );
        }
        println!(
            "\tif clock[18]!={} or clock[19]!={} or clock[20]!=0: return false",
            reading.runs, reading.merged_runs
        );
        println!("\treturn sw_clock_begin(edit clock: clock.as_mut_slice()) and clock[0]==0 and clock[18]==0");
    }
    recordings();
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

fn recordings() {
    use crate::{observe::write as w, space::case};
    for (i, cause) in [
        w::Cause::Log,
        w::Cause::Rows,
        w::Cause::Freeze,
        w::Cause::Job,
        w::Cause::Read,
        w::Cause::Write,
        w::Cause::Checksum,
        w::Cause::Sync,
        w::Cause::Slice,
        w::Cause::InlineSlice,
    ]
    .into_iter()
    .enumerate()
    {
        let labels = ["commit", "file", "async", "α", "frozen", "merge", "a", ""];
        w::start(|_, _| {});
        case("recording", i);
        println!("\tvar current: FixedArray[u32,2]=fixed_new()\n\tvar labels: FixedArray[u32,32]=fixed_new()\n\tvar state: FixedArray[u32,3]=fixed_new()\n\tvar pins: FixedArray[u64,32]=fixed_new()\n\tvar rows: FixedArray[u64,40]=fixed_new()\n\tvar work: FixedArray[u64,40]=fixed_new()\n\tvar drivers: FixedArray[u64,320]=fixed_new()\n\tvar jobs: FixedArray[u64,320]=fixed_new()");
        println!(
            "\tif not sw_job_reset(edit state: state.as_mut_slice(), start: true): return false"
        );
        let select = |idx: usize, n: usize| {
            let name = crate::space::literal(labels[idx].as_bytes());
            let mut matching: Vec<_> = (0..n)
                .filter(|&j| {
                    super::native::crc32(&[labels[j].as_bytes()]) & 7
                        == super::native::crc32(&[labels[idx].as_bytes()]) & 7
                })
                .collect();
            matching.reverse();
            let mut link = 0;
            let mut other = String::from("b\"\"");
            for j in matching.into_iter().chain([usize::MAX]) {
                let expect = if link == idx + 1 {
                    u32::MAX as usize
                } else {
                    j.wrapping_add(1)
                };
                println!("\tif sw_label_probe(labels: labels.as_slice(), name: {name}, other: {other}, link: {link}, edit current: current.as_mut_slice())!={expect}: return false");
                if expect == u32::MAX as usize || expect == 0 {
                    break;
                }
                other = crate::space::literal(labels[j].as_bytes());
                link = expect;
            }
            if idx == n {
                println!("\tif not sw_label_install(edit labels: labels.as_mut_slice(), n: {n}, name: {name}, edit current: current.as_mut_slice()): return false");
            }
            println!("\tif current[0]!={}: return false", idx + 1);
        };
        let charge = |bytes, nanos| {
            let span = w::span(cause, bytes);
            time::tick(nanos);
            drop(span);
            println!("\tif not sw_profile_charge(current: current.as_slice(), edit labels: labels.as_mut_slice(), edit total: work.as_mut_slice(), edit drivers: drivers.as_mut_slice(), edit jobs: jobs.as_mut_slice(), cause: {i}, bytes: {bytes}, nanos: {nanos}): return false");
        };
        for j in 0..8 {
            let file = (j * 8 + i) as u32;
            w::driver(labels[j]);
            select(j, j);
            w::begin(file, "flush", [1, 2].into_iter(), 13 + j as u64);
            println!("\tif sw_profile_begin(edit state: state.as_mut_slice(), edit pins: pins.as_mut_slice(), current: current.as_slice(), edit rows: rows.as_mut_slice(), file: {file}, frozen: {})!={j}: return false",13+j);
            let active = w::job(file);
            println!("\tif sw_profile_enter(edit current: current.as_mut_slice(), next: sw_profile_job(state: state.as_slice(), pins: pins.as_slice(), file: {file}))!=0: return false");
            if j != 7 {
                charge(12 + j as u64, 3);
            }
            w::driver(labels[0]);
            select(0, j + 1);
            let unknown = w::job(400);
            println!("\tlet held{j}=sw_profile_enter(edit current: current.as_mut_slice(), next: sw_profile_job(state: state.as_slice(), pins: pins.as_slice(), file: 400))");
            charge(145, 18);
            drop(unknown);
            println!("\tif sw_profile_enter(edit current: current.as_mut_slice(), next: held{j})!=0: return false");
            charge(99, 5);
            drop(active);
            println!("\tif sw_profile_enter(edit current: current.as_mut_slice(), next: 0)!={}: return false",j+1);
            if j % 2 == 0 {
                w::published(file, j as u64);
                println!("\tif not sw_profile_publish(state: state.as_slice(), pins: pins.as_slice(), current: current.as_slice(), edit rows: rows.as_mut_slice(), file: {file}, bytes: {j}): return false");
            }
            if j == 3 {
                println!("\tif not sw_label_grow(edit labels: labels.as_mut_slice(), n: 4): return false");
            }
        }
        w::published(400, 199);
        println!("\tif sw_profile_publish(state: state.as_slice(), pins: pins.as_slice(), current: current.as_slice(), edit rows: rows.as_mut_slice(), file: 400, bytes: 199): return false");
        let result = w::finish();
        let check = |array: &str, at: usize, work: w::Work| {
            for (k, v) in [work.bytes, work.calls, work.nanos, work.max_nanos]
                .into_iter()
                .enumerate()
            {
                println!("\tif {array}[{}]!={v}: return false", at + i * 4 + k);
            }
        };
        check("work", 0, result.work[i]);
        for (j, job) in result.jobs.values().enumerate() {
            let index = |driver: &str| labels.iter().position(|&s| s == driver).unwrap() + 1;
            for (k, v) in [
                u64::from(job.file),
                index(job.driver) as u64,
                job.frozen,
                job.published_by.map_or(0, index) as u64,
                job.output.unwrap_or(0),
            ]
            .into_iter()
            .enumerate()
            {
                println!("\tif rows[{}]!={v}: return false", j * 5 + k);
            }
            check("jobs", j * 40, job.work[i]);
            println!(
                "\tif labels[{}]!={}: return false",
                j * 4 + 3,
                u32::from(result.drivers.contains_key(labels[j]))
            );
            if let Some(work) = result.drivers.get(labels[j]) {
                check("drivers", j * 40, work[i]);
            }
        }
        println!("\treturn state[1]=={}", result.jobs.len());
    }
}

fn multipart() {
    use crate::{
        observed_format::*,
        space::{case, literal},
    };
    let available = matches!(Wide::for_reads(), Wide::Instructions(_));
    let wide = Wide::new();
    for (i, n) in [0, 1, 7, 15, 16, 17, 31, 32, 63, 64, 127]
        .into_iter()
        .enumerate()
    {
        let data = (0..n).map(|j| (j * 71 + 3) as u8).collect::<Vec<_>>();
        let mut sum = Checksum::default();
        READ_BYTES.take();
        wide.update(&mut sum, &data);
        let counts = READ_BYTES.take();
        case("crcprefix", i);
        println!(
            "\tlet n=sw_crc_prefix(size: {n})\n\treturn n=={} and {n}-n=={}",
            counts[1], counts[0]
        );
        let v = [&data[..n / 2], &[], &data[n / 2..], &[7, 1, 0, 2][..]];
        let parts = &v[..if i == 0 { 0 } else { 4 }];
        let want = checksum(parts);
        let counts = READ_BYTES.take();
        case("crcparts", i);
        println!("\tvar state: FixedArray[u32,3]=fixed_new()\n\tvar totals: FixedArray[u64,3]=fixed_new()");
        for use_host in [false, true] {
            println!("\tstate[0]=0");
            let mut bytes = "b\"\"".to_string();
            let mut raw = 0;
            let mut sum = Checksum::default();
            let count = parts.len();
            for (at, part) in parts.iter().enumerate() {
                println!("\tif sw_crc_next(edit state: state.as_mut_slice(), count: {count}, available: {use_host}, bytes: {bytes}, reply: {raw})!={} or state[1]!={at}: return false",if use_host{2}else{1});
                println!("\tif state[2]!={}: return false", !sum.finish());
                if use_host == available {
                    println!("\tif sw_read_work(form: {}, bytes: {}, edit totals: totals.as_mut_slice())!={}: return false",if use_host{2}else{0},part.len(),part.len());
                }
                sum.update(part);
                if use_host {
                    raw = !sum.finish()
                } else {
                    bytes = literal(part)
                }
            }
            println!("\tif sw_crc_next(edit state: state.as_mut_slice(), count: {count}, available: {use_host}, bytes: {bytes}, reply: {raw})!=0 or state[2]!={want}: return false");
        }
        println!(
            "\treturn totals[0]=={} and totals[2]=={}",
            counts[0], counts[2]
        );
    }
}
