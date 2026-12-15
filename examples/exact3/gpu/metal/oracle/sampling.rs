// Compile the original timestamp owner against a scripted Metal counter set.
// Sample counts, calibration pairs, allocation failures and resolve results
// are effect inputs. The owner selects and recycles buffers itself.
#![allow(non_snake_case, non_upper_case_globals)]
use std::cell::Cell;
use std::io::Write;

#[allow(dead_code)]
#[path = "gm_candidate.rs"]
mod candidate;
#[path = "gm_reference.rs"]
mod reference;

const MTLCounterErrorValue: u64 = u64::MAX;
type Obj<T> = Box<T>;
type ProtocolObject<T> = T;
trait MTLCounterSet {}
impl MTLCounterSet for () {}
trait MTLCounterSampleBuffer {
    fn sampleCount(&self) -> usize;
    fn id(&self) -> u32;
    fn missing(&self) -> bool;
}
struct Buffer(usize, u32, bool);
impl MTLCounterSampleBuffer for Buffer {
    fn sampleCount(&self) -> usize {
        self.0
    }
    fn id(&self) -> u32 {
        self.1
    }
    fn missing(&self) -> bool {
        self.2
    }
}
#[derive(Default)]
struct Driver {
    unavailable: bool,
    fail: Cell<bool>,
    capacity: Cell<Option<usize>>,
    missing: Cell<bool>,
    issued: Cell<u32>,
    clock: Cell<bool>,
}
trait MTLDevice {
    fn driver(&self) -> &Driver;
}
impl MTLDevice for Driver {
    fn driver(&self) -> &Driver {
        self
    }
}
#[derive(Debug, PartialEq)]
enum ReplyBody {
    PassTime { pass: u32, nanos: Option<u64> },
}
mod ffi {
    use super::*;
    pub fn timestamp_counter_set(raw: &dyn MTLDevice) -> Option<Obj<dyn MTLCounterSet>> {
        if raw.driver().unavailable {
            None
        } else {
            Some(Box::new(()))
        }
    }
    pub fn sample_timestamps(raw: &dyn MTLDevice) -> (u64, u64) {
        if raw.driver().clock.replace(true) {
            (13, 22)
        } else {
            (10, 20)
        }
    }
    pub fn counter_sample_buffer(
        raw: &dyn MTLDevice,
        _: &Obj<dyn MTLCounterSet>,
        n: usize,
    ) -> Result<Obj<dyn MTLCounterSampleBuffer>, String> {
        let d = raw.driver();
        if d.fail.replace(false) {
            return Err("no buffer".into());
        }
        d.issued.set(d.issued.get() + 1);
        Ok(Box::new(Buffer(
            d.capacity.get().unwrap_or(n),
            d.issued.get(),
            d.missing.get(),
        )))
    }
    pub fn resolve_timestamps(b: &Obj<dyn MTLCounterSampleBuffer>, n: usize) -> Option<Vec<u64>> {
        if b.missing() || n == 0 {
            return None;
        }
        Some(
            (0..n)
                .map(|i| [7, 10, 21, 12, u64::MAX, 1, 0, 1][i % 8])
                .collect(),
        )
    }
}

#[test]
fn samples() {
    let mut file = super::gm_oracle::vector_file("sampling.tsv");
    let unavailable = Driver {
        unavailable: true,
        ..Default::default()
    };
    let err = reference::Timestamps::new(&unavailable).err().unwrap();
    writeln!(file, "error {err}").unwrap();
    for (expected, capacity, n, missing) in [
        (0, 0, 0, false),
        (1, 1, 3, false),
        (1, 2, 4, false),
        (2, 3, 3, false),
        (4, 8, 4, false),
        (4, 8, 4, true),
        (32, 64, 33, false),
        (33, 128, 1, false),
        (2047, 4094, 2, false),
        (2048, 8192, 2050, false),
        (2049, 4096, 1, false),
    ] {
        let dev = Driver::default();
        dev.capacity.set(Some(capacity));
        dev.missing.set(missing);
        let mut ts = reference::Timestamps::new(&dev).unwrap();
        let mut sub = ts.begin(&dev, expected).unwrap();
        let (_, _, cap) = sub.observe();
        let mut slots = vec![];
        for i in 0..n {
            let pass = u32::MAX - i;
            slots.push(
                sub.attach_pass(pass)
                    .map_or(u32::MAX, |(_, a, b)| ((a << 16) | b) as u32),
            );
        }
        let resolved = sub.observed_samples();
        let samples = ffi::resolve_timestamps(sub.observed_buffer(), resolved).unwrap_or_default();
        let replies = ts.finish(&dev, sub);
        write!(
            file,
            "passes {expected} {capacity} {cap} {resolved} {} {}",
            replies.len(),
            samples.len()
        )
        .unwrap();
        for sample in samples {
            write!(file, " {sample}").unwrap();
        }
        for (slot, ReplyBody::PassTime { pass, nanos }) in slots.into_iter().zip(replies) {
            write!(file, " {pass} {slot} {}", nanos.unwrap_or(u64::MAX)).unwrap();
        }
        writeln!(file).unwrap();
    }
}

#[test]
fn reuse() {
    let mut f = super::gm_oracle::vector_file("reuse.tsv");
    let raw = Driver::default();
    let mut ts = reference::Timestamps::new(&raw).unwrap();
    let mut seed = 0x93ca98124;
    for round in 0..18 {
        let mut subs = vec![];
        if round % 5 == 0 {
            ts.clear();
            writeln!(f, "2 0 0 0 0").unwrap();
            raw.fail.set(true);
            assert_eq!(ts.begin(&raw, 42).err().unwrap(), "no buffer");
            writeln!(f, "3 42 0 0 0").unwrap();
        }
        let demand = match round {
            0 => [1, 33, 65, 2049],
            1 => [32, 128, 64, 16],
            2 => [usize::MAX, 2048, 2047, 0],
            _ => std::array::from_fn(|_| (super::gm_oracle::rng(&mut seed) % 2600) as usize),
        };
        for expected in demand {
            let sub = ts.begin(&raw, expected).unwrap();
            let (id, n, cap) = sub.observe();
            writeln!(f, "0 {expected} {id} {n} {cap}").unwrap();
            subs.push(sub);
        }
        if round % 2 == 1 {
            subs.reverse();
        }
        for sub in subs {
            let (id, n, _) = sub.observe();
            assert!(ts.finish(&raw, sub).is_empty());
            writeln!(f, "1 0 {id} {n} 0").unwrap();
        }
    }
    ts.clear();
    writeln!(f, "2 0 0 0 0").unwrap();
}

// Compare the actual adapter and the unmodified owner over repeated loans.
// A native sample buffer is immutable. Later pages never sample again.
#[test]
fn paged_submission() {
    let mut total = 0;
    for (expected, capacity, n, missing) in [
        (2048, 8192, 2047, false),
        (2048, 8192, 2048, false),
        (2048, 8192, 2049, false),
        (1, 4096, 4099, false),
        (33, 64, 6147, false),
        (2048, 8192, 6147, true),
        (0, 0, 8201, false),
    ] {
        let driver = || {
            let d = Driver::default();
            d.capacity.set(Some(capacity));
            d.missing.set(missing);
            d
        };
        let (a, b) = (driver(), driver());
        let mut rust = reference::Timestamps::new(&a).unwrap();
        let mut laser = candidate::Timestamps::new(&b).unwrap();
        let mut left = rust.begin(&a, expected).unwrap();
        let mut right = laser.begin(&b, expected).unwrap();
        for i in 0..n {
            let pass = u32::MAX - i;
            assert_eq!(
                left.attach_pass(pass).map(|(_, x, y)| (x, y)),
                right.attach_pass(pass).map(|(_, x, y)| (x, y)),
                "pass {i} of {n}"
            );
        }
        assert_eq!(rust.finish(&a, left), laser.finish(&b, right));
        total += n;
    }
    println!("paged passes {total}");
}
