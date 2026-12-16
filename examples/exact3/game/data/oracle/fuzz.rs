//! R11: every reader of the shared modules against Rust on generated
//! inputs, a million per entry point by default (GDS_FUZZ_N). Built only
//! with --cfg gds_fuzz (shared/oracle/fuzz.sh): each row the oracle
//! writes goes to the K replay handler for its family instead of stdout.
//! Then the size limits that need slices near 4 GiB (F9: E28, E29),
//! lent as zeroed pages K never touches.
use exact_game_data::*;
use std::cell::RefCell;

#[allow(dead_code, non_camel_case_types, clippy::all)]
mod k {
    include!(concat!(env!("GDS_ABI"), "/harness.rs"));
}
#[allow(dead_code, non_camel_case_types, clippy::all)]
mod ks {
    include!(concat!(env!("GDS_ABI"), "/sort.rs"));
}
#[allow(dead_code, non_camel_case_types, clippy::all)]
mod kh {
    include!(concat!(env!("GDS_ABI"), "/shapes.rs"));
}
#[allow(dead_code, non_camel_case_types, clippy::all)]
mod kd {
    include!(concat!(env!("GDS_ABI"), "/diagnostics.rs"));
}

const FAMILIES: [&str; 5] = ["schema", "gdsvalue", "gdsevolve", "convert", "gdsdeclare"];

thread_local! {
    static TALLY: RefCell<[(u64, u64); 5]> = const { RefCell::new([(0, 0); 5]) };
}

pub fn sink(family: &str, row: &[u8]) {
    let id = FAMILIES.iter().position(|f| *f == family).unwrap_or_else(|| panic!("no fuzz route for {family}"));
    // GDS_FUZZ_CONTROL=1 flips each row's last byte: the comparison must
    // then report differences, or it is not asking K.
    let mut row = row.to_vec();
    if std::env::var_os("GDS_FUZZ_CONTROL").is_some() {
        if let Some(b) = row.last_mut() {
            *b ^= 1;
        }
    }
    let got = k::gds_fuzz_row(id as u32, &row);
    let ok = got == Ok(true);
    TALLY.with(|t| {
        let mut t = t.borrow_mut();
        t[id].0 += 1;
        if !ok {
            t[id].1 += 1;
            if t[id].1 <= 3 {
                let hex: String = row.iter().map(|b| format!("{b:02x}")).collect();
                eprintln!("MISMATCH {family} {got:?} {hex}");
            }
        }
    });
}

/// splitmix64.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    /// One to three edits: a bit flip, a byte set, a cut, an insert, a
    /// removal, a boundary u32 written over four bytes, or random bytes
    /// appended. At most 240 bytes.
    pub fn mutate(&mut self, seed: &[u8]) -> Vec<u8> {
        let mut b = seed.to_vec();
        for _ in 0..1 + self.below(3) {
            match self.below(7) {
                0 if !b.is_empty() => {
                    let i = self.below(b.len());
                    b[i] ^= 1 << self.below(8);
                }
                1 if !b.is_empty() => {
                    let i = self.below(b.len());
                    b[i] = self.next() as u8;
                }
                2 => {
                    let i = self.below(b.len() + 1);
                    b.truncate(i);
                }
                3 => {
                    let i = self.below(b.len() + 1);
                    b.insert(i, self.next() as u8);
                }
                4 if !b.is_empty() => {
                    let i = self.below(b.len());
                    b.remove(i);
                }
                5 if b.len() >= 4 => {
                    let i = self.below(b.len() - 3);
                    let v = [0u32, 1, 2, 255, 0x7fff_ffff, u32::MAX][self.below(6)];
                    b[i..i + 4].copy_from_slice(&v.to_le_bytes());
                }
                6 => {
                    for _ in 0..self.below(24) {
                        b.push(self.next() as u8);
                    }
                }
                _ => {}
            }
        }
        b.truncate(240);
        b
    }
}

fn field(tag: u32, shape: Shape) -> Field {
    Field { tag, name: "", shape, default: None }
}

/// A shape at most four deep. Capacities are none: a wire does not carry
/// them. Tags within a record or enum are distinct.
fn shape(rng: &mut Rng, depth: usize) -> Shape {
    use Shape::*;
    if depth >= 3 || rng.below(3) == 0 {
        return match rng.below(12) {
            0 => Bool,
            1 => U8,
            2 => U16,
            3 => U32,
            4 => U64,
            5 => I8,
            6 => I16,
            7 => I32,
            8 => I64,
            9 => F32,
            10 => F64,
            _ => Str(Cap::NONE),
        };
    }
    match rng.below(5) {
        0 => Seq(Box::new(shape(rng, depth + 1)), Cap::NONE),
        1 => Array(Box::new(shape(rng, depth + 1)), rng.below(4) as u32),
        2 => Option(Box::new(shape(rng, depth + 1))),
        3 => {
            let fields = (0..rng.below(4)).map(|i| field(3 * i as u32 + rng.below(3) as u32, shape(rng, depth + 1))).collect();
            Record(exact_game_data::Record { id: 1 + rng.below(3) as u64, name: "", fields, retired: Retired::default() })
        }
        _ => {
            let variants = (0..1 + rng.below(3))
                .map(|i| {
                    let fields = (0..rng.below(3)).map(|j| field(3 * j as u32 + rng.below(3) as u32, shape(rng, depth + 2))).collect();
                    Variant { tag: 3 * i as u32 + rng.below(3) as u32, name: "", fields, retired: Retired::default(), planned: Planned(true) }
                })
                .collect();
            Enum(exact_game_data::Enum { id: 10 + rng.below(3) as u64, name: "", variants })
        }
    }
}

/// A value of the shape, as Writer would put it.
fn value(s: &Shape, rng: &mut Rng, out: &mut Vec<u8>) {
    use Shape::*;
    let bytes = |n: usize, rng: &mut Rng, out: &mut Vec<u8>| {
        for _ in 0..n {
            out.push(rng.next() as u8)
        }
    };
    match s {
        Bool => out.push(rng.below(2) as u8),
        U8 | I8 => bytes(1, rng, out),
        U16 | I16 => bytes(2, rng, out),
        U32 | I32 | F32 => bytes(4, rng, out),
        U64 | I64 | F64 => bytes(8, rng, out),
        Str(_) => {
            let n = rng.below(4);
            out.extend((n as u32).to_le_bytes());
            out.extend((0..n).map(|i| b'a' + i as u8));
        }
        Seq(x, _) => {
            let n = rng.below(3);
            out.extend((n as u32).to_le_bytes());
            for _ in 0..n {
                value(x, rng, out);
            }
        }
        Array(x, n) => {
            for _ in 0..*n {
                value(x, rng, out);
            }
        }
        Option(x) => {
            let some = rng.below(2) == 1;
            out.push(some as u8);
            if some {
                value(x, rng, out);
            }
        }
        Record(r) => {
            for f in &r.fields {
                value(&f.shape, rng, out);
            }
        }
        Enum(e) => {
            let v = &e.variants[rng.below(e.variants.len())];
            out.extend(v.tag.to_le_bytes());
            for f in &v.fields {
                value(&f.shape, rng, out);
            }
        }
    }
}

/// A current shape for a saved one: the same, records with their fields
/// reordered or one dropped and retired, or now and then another shape.
fn reshape(s: &Shape, rng: &mut Rng) -> Shape {
    use Shape::*;
    if rng.below(12) == 0 {
        return shape(rng, 1);
    }
    match s {
        Seq(x, c) => Seq(Box::new(reshape(x, rng)), *c),
        Array(x, n) => Array(Box::new(reshape(x, rng)), *n),
        Option(x) => Option(Box::new(reshape(x, rng))),
        Record(r) => {
            let mut r = r.clone();
            for f in r.fields.iter_mut() {
                f.shape = reshape(&f.shape, rng);
            }
            if r.fields.len() > 1 && rng.below(2) == 0 {
                let i = rng.below(r.fields.len());
                let j = rng.below(r.fields.len());
                r.fields.swap(i, j);
            }
            if !r.fields.is_empty() && rng.below(4) == 0 {
                let gone = r.fields.remove(rng.below(r.fields.len()));
                if rng.below(2) == 0 {
                    r.retired = Retired(vec![gone.tag]);
                }
            }
            Record(r)
        }
        Enum(e) => {
            let mut e = e.clone();
            for v in e.variants.iter_mut() {
                for f in v.fields.iter_mut() {
                    f.shape = reshape(&f.shape, rng);
                }
                if v.fields.len() > 1 && rng.below(2) == 0 {
                    v.fields.reverse();
                }
            }
            Enum(e)
        }
        other => other.clone(),
    }
}

fn wire(rng: &mut Rng) -> Vec<u8> {
    if rng.below(4) == 0 {
        let n = rng.below(40);
        (0..n).map(|_| rng.next() as u8).collect()
    } else {
        let seed = super::shape_bytes(&shape(rng, 0));
        rng.mutate(&seed)
    }
}

fn limits() {
    // E28: SortScratch takes up to 2^31 - 1 keys, while 2n fits u32. Code
    // 8 asks for the pairs before a key is read; one more key is refused.
    let edge = (1usize << 31) - 1;
    let keys = vec![0u64; edge + 1];
    for (n, code) in [(1usize << 30, 8), ((1 << 30) - 1, 8), (edge, 8), (edge + 1, 9)] {
        let s = ks::gds_sort_by_key(&keys[..n], &mut [], &mut [], &mut [], 0).unwrap();
        assert_eq!((s.code, s.n), (code, n as u32), "sort limit at {n}");
        if code == 8 {
            assert_eq!((s.pairs as u64, s.slots as usize), (2 * n as u64, n), "sort request at {n}");
        }
    }
    drop(keys);
    // E29: a fragment's request of 4,294,967,294 bytes is a size; one more
    // is refused. "E0099", no text, then format bytes, in 512 bytes.
    let data = vec![0u8; 4_294_967_285];
    let mut bytes = vec![0u8; 512];
    let mut notes = kd::gds_notes().unwrap();
    let mut f = kd::gds_fragment_empty().unwrap();
    assert_eq!(kd::gds_fragment_new(&mut notes, &mut bytes, &mut f, b"E0099", b"", 0).unwrap(), 0);
    for (n, want) in [(4_294_967_284usize, 4_294_967_294u32), (4_294_967_285, u32::MAX)] {
        let got = kd::gds_fragment_argument(&mut notes, &mut bytes, &mut f, 6, 0, &data[..n]).unwrap();
        assert_eq!(got, want, "fragment request for {n} format bytes");
    }
    // E27: a Bool shape at the front of 512 MiB of zeros reads one byte
    // into a header and one node, as Rust's Shape::decode reads one.
    let zeros = vec![0u8; 512 << 20];
    let mut r = Reader::new(&zeros);
    assert_eq!(Shape::decode(&mut r), Ok(Shape::Bool));
    let mut graph = kh::gds_graph().unwrap();
    let mut words = [0u64; 20];
    let s = kh::gds_shape_decode(&mut graph, &mut words, &zeros).unwrap();
    assert_eq!((s.code, s.read as usize, graph.words), (0, r.position(), 20), "front-of-input decode");
    println!("limits sort 4 fragment 2 decode 1");
}

pub fn run() {
    let n: usize = std::env::var("GDS_FUZZ_N").map(|v| v.parse().unwrap()).unwrap_or(1_000_000);
    let mut rng = Rng(0x5eed_6d61_7461);
    let clock = std::time::Instant::now();
    let lap = |name: &str| eprintln!("time {name} {:.1}s", clock.elapsed().as_secs_f64());
    for _ in 0..n {
        let w = wire(&mut rng);
        super::shape_case(&w);
    }
    lap("schema");
    for _ in 0..n {
        let w = wire(&mut rng);
        super::shared::declare_case(&w);
    }
    lap("gdsdeclare");
    super::shared::fuzz_values(n, &mut rng);
    lap("gdsvalue");
    super::shared::fuzz_evolve(n, &mut rng);
    lap("gdsevolve");
    // A fault row reads a generated value as written: under CountUnbounded
    // a mutated count of zero-width items walks billions of steps on both
    // sides, which costs time and tests nothing more.
    let faults = [CodecFault::None, CodecFault::None, CodecFault::None, CodecFault::CountInBytes, CodecFault::CountUnbounded];
    for _ in 0..n {
        // Locating (mode 1) reads the saved shape alone, so it gets one.
        let mode = rng.below(2) as u32;
        let a = shape(&mut rng, 0);
        let b = if mode == 0 { reshape(&a, &mut rng) } else { a.clone() };
        let mut src = Vec::new();
        value(&a, &mut rng, &mut src);
        let fault = faults[rng.below(faults.len())];
        if fault == CodecFault::None && rng.below(2) == 0 {
            src = rng.mutate(&src);
        }
        src.truncate(240);
        super::extras::conversion(&a, &b, &src, &[], mode, u32::MAX, fault);
    }
    lap("convert");
    let mut failed = 0;
    TALLY.with(|t| {
        for (name, (seen, bad)) in FAMILIES.iter().zip(t.borrow().iter()) {
            println!("fuzz {name} {seen} compared, {bad} differ");
            failed += bad;
        }
    });
    limits();
    if failed > 0 {
        std::process::exit(1);
    }
}
