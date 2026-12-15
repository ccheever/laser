#[path="storage/scalars.rs"]
mod scalars;
mod style;
mod values;
// Test driver only. The unmodified exact-layout crate supplies every reference answer.
use exact_layout::*;
use std::cell::Cell;
use std::io::{BufWriter, Write};

type Words = [u32; 64];
type U = LayoutUnit;

struct Random(u64);
impl Random {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    fn coordinate(&mut self) -> u32 {
        match self.next() % 8 {
            0 => i32::MIN as u32,
            1 => i32::MAX as u32,
            2 => 0,
            3 => u32::MAX,
            _ => self.next(),
        }
    }
}

struct Cases {
    file: BufWriter<std::fs::File>,
    total: usize,
}
impl Cases {
    fn check(&mut self, input: Words, expected: &[u32]) {
        let mut actual = [0xdeadbeef; 64];
        actual[..expected.len()].copy_from_slice(expected);
        let count = expected.len();
        for w in input.into_iter().chain([count as u32]).chain(actual) {
            self.file.write_all(&w.to_le_bytes()).unwrap();
        }
        self.total += 1;
    }
}

struct Source(Cell<u32>, Result<LeafMetrics, LeafFailure>);
impl MeasureLeaf for Source {
    fn measure(&self, known: [Option<U>; 2]) -> Result<LeafMetrics, LeafFailure> {
        assert_eq!(known, [None, None]);
        self.0.set(self.0.get() + 1);
        self.1
    }
}
const AXES: [HostAxis; 3] = [HostAxis::Definite, HostAxis::Maximum, HostAxis::Fit];

fn unit(n: u32) -> U {
    U::from_raw(n as i32)
}
fn rect(a: &[u32]) -> LayoutRect {
    LayoutRect {
        x: unit(a[0]),
        y: unit(a[1]),
        width: unit(a[2]),
        height: unit(a[3]),
    }
}

fn measure(cases: &mut Cases, input: Words) {
    let v = input;
    let limits = |start: usize| MinMaxSizes {
        min_content: unit(v[start]),
        max_content: unit(v[start + 1]),
    };
    let mut m = LeafMetrics::fixed([unit(v[3]), unit(v[4])]);
    m.contributions = [limits(5), limits(7)];
    m.ratio = (v[9] != 0).then(|| f64::from_bits(u64::from(v[10]) | u64::from(v[11]) << 32));
    let source = Source(
        Cell::new(0),
        match v[12] {
            0 => Ok(m),
            1 => Err(LeafFailure::Unavailable),
            2 => Err(LeafFailure::InvalidReply),
            _ => Err(LeafFailure::HasChildren),
        },
    );
    let axes = [AXES[v[1] as usize], AXES[v[2] as usize]];
    match HostBlock::measure(&source, axes) {
        Ok(b) => {
            let [x, y] = b.used(rect(&v[13..]), [unit(v[17]), unit(v[18])]);
            let offer = b.offer().map(|a| match a {
                Available::Definite(x) => x.raw() as u32,
                _ => unreachable!(),
            });
            cases.check(
                input,
                &[
                    source.0.get(),
                    0,
                    x.raw() as u32,
                    y.raw() as u32,
                    0,
                    offer[0],
                    0,
                    offer[1],
                ],
            );
        }
        Err(e) => cases.check(input, &[source.0.get(), 1 + e as u32]),
    }
}

fn host_cases(cases: &mut Cases, rng: &mut Random) {
    let mut v = [0; 64];
    v[0] = 1;
    v[2] = 1;
    v[3..9].fill(128);
    measure(cases, v);
    v[12] = 1;
    measure(cases, v);
    v[12] = 0;
    v[3..9].fill(u32::MAX);
    measure(cases, v);
    for i in 0..4096 {
        let mut v = [0; 64];
        v[0] = 1;
        v[1] = i % 3;
        v[2] = (i / 3) % 3;
        v[3] = rng.next() >> 1;
        v[4] = rng.next() >> 1;
        v[6] = v[3];
        v[8] = v[4];
        match i % 16 {
            0..=3 => v[3 + (i % 4) as usize] = rng.coordinate(),
            4 => v[7] = rng.coordinate(),
            5 => v[8] = rng.coordinate(),
            6 => v[12] = rng.next() % 3 + 1,
            7..=10 => {
                v[9] = 1;
                let bits = [
                    0f64,
                    -1.,
                    f64::INFINITY,
                    f64::NAN,
                    f64::from_bits(1),
                    1.5,
                    f64::MAX,
                ][(rng.next() % 7) as usize]
                    .to_bits();
                v[10] = bits as u32;
                v[11] = (bits >> 32) as u32;
            }
            _ => (),
        }
        for word in &mut v[13..19] {
            *word = rng.coordinate();
        }
        measure(cases, v);
    }
}

fn main() {
    let mut cases = Cases {
        file: BufWriter::new(std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap()),
        total: 0,
    };
    let mut rng = Random(0x5eed_1186_aa55_aa55);
    #[cfg(observed)]
    {
        style::generate(&mut cases);
        return;
    }
    host_cases(&mut cases, &mut rng);
    values::harvested(&mut cases, std::env::args().nth(2).unwrap());
    values::generated(&mut cases, &mut rng);
    style::generate(&mut cases);
    scalars::generate(&mut cases, std::path::Path::new(&std::env::args().nth(2).unwrap()).parent().unwrap());
    cases.file.flush().unwrap();
    println!("Rust produced {} vectors", cases.total);
}
