//! @ref LLP 0050.001.008#moving-the-pc-field
#![allow(dead_code)]
#[path = "decode.rs"]
mod k;
mod walk;
use k::{LaserMutSlice, LaserSlice};
use std::hint::black_box;
use walk::{ABSENT, WIDTH};

mod record_slots;
use record_slots::{Place, Tagged, Triple, scan, twice};

type Entry<T> =
    unsafe extern "C" fn(LaserSlice<u8>, LaserMutSlice<T>, LaserSlice<u8>, *mut u64) -> u32;
unsafe extern "C" {
    fn dense_pair(
        a: LaserSlice<u8>,
        b: LaserMutSlice<u32>,
        c: LaserSlice<u8>,
        out: *mut u64,
    ) -> u32;
    fn dense_control(
        a: LaserSlice<u8>,
        b: LaserMutSlice<u32>,
        c: LaserSlice<u8>,
        out: *mut u64,
    ) -> u32;
    fn tagged_pair(
        a: LaserSlice<u8>,
        b: LaserMutSlice<Tagged>,
        c: LaserSlice<u8>,
        out: *mut u64,
    ) -> u32;
    fn tagged_control(
        a: LaserSlice<u8>,
        b: LaserMutSlice<Tagged>,
        c: LaserSlice<u8>,
        out: *mut u64,
    ) -> u32;
    fn triple_pair(
        a: LaserSlice<u8>,
        b: LaserMutSlice<Triple>,
        c: LaserSlice<u8>,
        out: *mut u64,
    ) -> u32;
    fn triple_control(
        a: LaserSlice<u8>,
        b: LaserMutSlice<Triple>,
        c: LaserSlice<u8>,
        out: *mut u64,
    ) -> u32;
    fn triple_entry(
        a: LaserSlice<u8>,
        b: LaserMutSlice<Triple>,
        c: LaserSlice<u8>,
        out: *mut u64,
    ) -> u32;
    fn dense_entry(
        a: LaserSlice<u8>,
        b: LaserMutSlice<u32>,
        c: LaserSlice<u8>,
        out: *mut u64,
    ) -> u32;
    fn tagged_entry(
        a: LaserSlice<u8>,
        b: LaserMutSlice<Tagged>,
        c: LaserSlice<u8>,
        out: *mut u64,
    ) -> u32;
}

trait Slot: Place + Copy + Eq + std::fmt::Debug {
    const ENTRY: Entry<Self>;
    fn new(i: u32) -> Self;
    const CONTROL: Entry<Self>;
    const PAIR: Entry<Self>;
    fn read(self) -> u64;
}

impl Slot for u32 {
    const ENTRY: Entry<Self> = dense_entry;
    const CONTROL: Entry<Self> = dense_control;
    const PAIR: Entry<Self> = dense_pair;
    fn new(i: u32) -> Self {
        i.wrapping_add(0xdead0000)
    }

    fn read(self) -> u64 {
        self as u64
    }
}

impl Slot for Tagged {
    const ENTRY: Entry<Self> = tagged_entry;
    const CONTROL: Entry<Self> = tagged_control;
    const PAIR: Entry<Self> = tagged_pair;
    fn new(i: u32) -> Self {
        Self {
            pc: u32::new(i),
            tag: i | 0x80000000,
        }
    }

    fn read(self) -> u64 {
        self.pc as u64 ^ self.tag as u64
    }
}

impl Slot for Triple {
    const ENTRY: Entry<Self> = triple_entry;
    const CONTROL: Entry<Self> = triple_control;
    const PAIR: Entry<Self> = triple_pair;
    fn new(i: u32) -> Self {
        Self {
            pc: u32::new(i),
            tag: 0x80000000 | i,
            origin: !i,
        }
    }
    fn read(self) -> u64 {
        u64::from(self.pc ^ self.tag ^ self.origin)
    }
}

fn view(s: &[u8]) -> LaserSlice<u8> {
    LaserSlice {
        ptr: s.as_ptr(),
        len: s.len().try_into().unwrap(),
    }
}

#[inline(always)]
fn destination<T>(slots: &mut [T]) -> LaserMutSlice<T> {
    LaserMutSlice {
        ptr: slots.as_mut_ptr(),
        len: slots.len().try_into().unwrap(),
    }
}

// Check what the real adapter builds without invoking an invalid call.
fn descriptor<T: Slot>() {
    let mut rows = [T::new(0), T::new(1)];
    let raw = destination(&mut rows);
    let fits = |p: *const T, n: u32| p == rows.as_ptr() && n as usize == rows.len();
    assert!(fits(raw.ptr, raw.len));
    assert!(!fits(raw.ptr.wrapping_add(1), raw.len));
    assert!(!fits(raw.ptr, size_of_val(&rows) as u32));
}

#[inline(always)]
fn boundary<T: Slot>(code: &[u8], slots: &mut [T], entry: Entry<T>, out: &mut u64) -> u64 {
    let dest = destination(slots);
    // SAFETY: the private typed entry consumes a count of T, not a byte
    // count. All cells are initialized, the two mutable loans disjoint.
    let status = unsafe { entry(view(code), dest, view(&WIDTH), out) };
    assert_eq!(status, 0);
    *out
}

fn original<T: Slot>(code: &[u8], rows: &mut [T]) -> u64 {
    let mut saved = ABSENT;
    let mut pc = 0;
    for row in rows {
        if pc == code.len() {
            break;
        }
        let Ok(op) = ibex_bc::decode_inst(code, pc) else {
            return ABSENT;
        };
        *row.pc() = op.pc as u32;
        saved = op.pc as u64;
        pc += op.len as usize;
    }
    if pc == code.len() { saved } else { ABSENT }
}

const ARMS: [&str; 7] = ["k", "native", "typed", "matched", "k2", "twice", "pair"];

// One inspected call site per physical type for tests and samples alike.
#[inline(never)]
fn execute<T: Slot>(id: usize, code: &[u8], rows: &mut [T], consumer: bool, out: &mut u64) -> u64 {
    let result = match id {
        0 | 4 => boundary(code, rows, T::ENTRY, out),
        1 => scan(code, rows, &WIDTH),
        5 => twice(code, rows, &WIDTH),
        6 => boundary(code, rows, T::PAIR, out),
        3 => boundary(code, rows, T::CONTROL, out),
        2 => original(code, rows),
        _ => unreachable!(),
    };
    // The application can observe the prefix only on success. Full
    // batches supply the exact count independently from the fixture.
    if consumer && result != ABSENT {
        rows.iter().fold(result, |a, r| a.wrapping_add(r.read()))
    } else {
        result
    }
}

fn check<T: Slot>(code: &[u8], cap: usize, prefill: bool) {
    let mut initial: Vec<T> = (0..cap + 2).map(|i| T::new(i as u32)).collect();
    let mut expected = initial.clone();
    let mut words: Vec<_> = initial.iter_mut().map(|r| *r.pc()).collect();
    let answer = original(code, &mut words[1..=cap]);
    for (dst, pc) in expected.iter_mut().zip(words) {
        *dst.pc() = pc;
    }
    if prefill {
        initial.clone_from(&expected);
    }
    for id in 0..ARMS.len() {
        let mut got = initial.clone();
        let mut ret = [0x4444555566667777u64; 3];
        let actual = execute(id, code, &mut got[1..=cap], false, &mut ret[1]);
        assert_eq!((ret[0], ret[2]), (0x4444555566667777, 0x4444555566667777));
        assert_eq!(answer, actual, "{} capacity {cap}", ARMS[id]);
        assert_eq!(got, expected, "{} capacity {cap}", ARMS[id]);
    }
}

fn verify(code: &[u8], cap: usize) {
    for filled in [false, true] {
        check::<u32>(code, cap, filled);
        check::<Tagged>(code, cap, filled);
        check::<Triple>(code, cap, filled);
    }
}

fn measure<T: Slot>(
    label: &str,
    cases: &[(&[u8], usize)],
    total: usize,
    full: bool,
    seed: &mut u64,
) {
    let mut batches: Vec<_> = cases
        .iter()
        .map(|&(src, n)| (src, (0..n).map(|i| T::new(i as u32)).collect::<Vec<T>>()))
        .collect();
    let bytes = cases.iter().map(|x| x.1).sum::<usize>() * size_of::<T>();
    eprintln!("{label} {} functions {bytes} scratch bytes", cases.len());
    let reps = (2_000_000 / total).max(1);
    let mut out = 0;
    for (src, buf) in &mut batches {
        let oracle = execute(2, src, buf, true, &mut out);
        for id in 0..ARMS.len() {
            assert_eq!(oracle, execute(id, src, buf, true, &mut out));
        }
    }
    for (part, consume) in [("entry", false), ("use", true)] {
        if consume && !full {
            continue;
        }
        // One warmup and two complete blocks per process. Every arm
        // occupies each position once per randomized rotation block.
        for block in 0..3 {
            let mut order = [0, 1, 2, 3, 4, 5, 6];
            for i in (1..order.len()).rev() {
                *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                order.swap(i, (*seed >> 32) as usize % (i + 1));
            }
            for round in 0..if block == 0 { 1 } else { ARMS.len() } {
                for &i in &order {
                    let start = std::time::Instant::now();
                    for _ in 0..reps {
                        for (src, buf) in &mut batches {
                            black_box(execute(
                                black_box(i),
                                black_box(*src),
                                black_box(buf),
                                consume,
                                &mut out,
                            ));
                            black_box(&buf);
                        }
                    }
                    let ns = start.elapsed().as_nanos() as f64 / reps as f64;
                    if block > 0 {
                        println!("{label}-{part},{block},{round},{},{ns:.4}", ARMS[i]);
                    }
                }
                order.rotate_left(1);
            }
        }
    }
}

fn main() {
    descriptor::<u32>();
    descriptor::<Tagged>();
    descriptor::<Triple>();
    let mut args = std::env::args().skip(1);
    let mut seed = args.next().unwrap().parse::<u64>().unwrap();
    let mut checks = 0;
    for b in 0..=255 {
        for cap in [0, 1, 2, 3, 4, 9] {
            for src in [&[][..], &[1, 1, b], &[1, 1, b, 1, 1, 1, 1, 1, 1, 1, 1, 1]] {
                verify(src, cap);
                checks += 1;
            }
        }
    }
    for path in args {
        let file = std::fs::read(&path).unwrap();
        let module = ibex_bc::verify_module_header(&file).unwrap();
        let mut cases = Vec::new();
        for i in 0..module.header.num_functions {
            let src = module
                .function_code(&module.function_meta(i).unwrap())
                .unwrap();
            let n = ibex_bc::decode_all(src).unwrap().len();
            for cap in [0, n / 2, n.saturating_sub(1), n, n + 1] {
                verify(src, cap);
                checks += 1;
            }
            cases.push((src, n));
        }
        let name = std::path::Path::new(&path)
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap();
        let total = cases.iter().map(|x| x.1).sum();
        for mode in ["full", "half"] {
            if mode == "half" {
                for case in &mut cases {
                    case.1 /= 2;
                }
            }
            measure::<u32>(
                &format!("{name}-{mode}-dense"),
                &cases,
                total,
                mode == "full",
                &mut seed,
            );
            measure::<Triple>(
                &format!("{name}-{mode}-triple"),
                &cases,
                total,
                mode == "full",
                &mut seed,
            );
            measure::<Tagged>(
                &format!("{name}-{mode}-tagged"),
                &cases,
                total,
                mode == "full",
                &mut seed,
            );
        }
    }
    eprintln!("{checks} case visits per layout and initialization passed");
}
