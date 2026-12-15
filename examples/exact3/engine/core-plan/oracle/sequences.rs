// Long sequences mix edits in and out of a checkpoint. Observe each
// response and its charge before checking the post-call index.
extern crate alloc;
use std::rc::Rc;
mod stock {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-plan/src/lists/index/geometry.rs"
    ));
}
mod port {
    include!("adapter/index.rs");
}
struct Rand(u64);
impl Rand {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn height(&mut self) -> f64 {
        match self.next() % 32 {
            0 => 0.,
            1 => -0.,
            2 => -1.,
            3 => f64::INFINITY,
            4 => f64::NAN,
            5 => f64::MAX,
            6 => f64::MAX / 2.,
            7 => 0.009,
            8 => 0.01,
            _ => (self.next() % 1024) as f64 / 8.,
        }
    }
}
const SEED: u64 = 0x4914_d6d3_cc1e_f891;
fn main() {
    let keys: Vec<Rc<str>> = [
        "",
        "\0",
        "\n",
        "abc",
        "字",
        "🦊",
        "é",
        "a\0",
        "300f3c06c656",
        "2957ab39b58d",
        "x",
        "xx",
        "xxx",
        "a",
        "b",
        "c",
        "d",
        "y",
        "z",
    ]
    .into_iter()
    .map(Rc::from)
    .collect();
    let mut rng = Rand(SEED);
    let mut refusals = 0;
    let mut calls = 0;
    let mut rollbacks = 0;
    for batch in 0..10_000 {
        let start = rng.0;
        let mut a = stock::SizeIndex::new(1.25).unwrap();
        let mut b = port::SizeIndex::new(1.25).unwrap();
        for step in 0..100 {
            let seed = rng.0;
            let n = a.len();
            let op = rng.next() % 22;
            let i = rng.next() % (n + 1);
            let j = i + rng.next() % (n - i + 1);
            let key = &keys[rng.next() % keys.len()];
            let height = rng.height();
            let gap = rng.height();
            let mut rows: Vec<_> = (0..rng.next() % 8)
                .map(|_| keys[rng.next() % keys.len()].clone())
                .collect();
            if rng.next() % 2 == 0 {
                rows.sort();
                rows.dedup();
            }
            let kept: Vec<_> = (0..n).filter(|_| rng.next() % 2 == 0).collect();
            let id = format!(
                "batch {batch} start {start:x} step {step} seed {seed:x} op {op} len {n} {i}..{j} {key:?} {height:?} {gap:?} {rows:?} {kept:?}"
            );
            macro_rules! invoke {
                ($m:ident,$s:ident) => {{
                    let before = $m::work::entries();
                    let answer = match op {
                        0 => format!("{:?}", $s.arm()),
                        1 => format!("{:?}", $s.disarm()),
                        2 => format!("{:?}", $s.rollback()),
                        3 | 4 => format!("{:?}", $s.push_front(key.clone())),
                        5 | 6 => format!("{:?}", $s.push_back(key.clone())),
                        7 => format!("{:?}", $s.pop_front()),
                        8 => format!("{:?}", $s.pop_back()),
                        9 | 10 => format!("{:?}", $s.replace_keys(rows.clone(), None)),
                        11 | 12 => format!(
                            "{:?}",
                            $s.splice_keys(i, j, rows.iter().map(|k| (k.clone(), None)).collect())
                        ),
                        13 => format!("{:?}", $s.resize(height, gap, &kept)),
                        14 => format!("{:?}", $s.invalidate_all()),
                        15 => format!("{:?}", $s.invalidate_row(key)),
                        16 | 17 => format!("{:?}", $s.spread_estimates(i..j, height)),
                        18 | 19 => format!(
                            "{:?}",
                            $s.measurement_token_at(i)
                                .map(|t| $s.set_measured_height_at(i, t, height))
                        ),
                        20 => format!("{:?}", $s.prefix(i).map(f64::to_bits)),
                        _ => format!("{:?}", $s.row_at(height)),
                    };
                    (answer, $m::work::entries() - before)
                }};
            }
            let expected = invoke!(stock, a);
            let actual = invoke!(port, b);
            assert_eq!(actual, expected, "{id}");
            assert_eq!(b.order(), a.order(), "{id}");
            assert_eq!(
                b.total_height().to_bits(),
                a.total_height().to_bits(),
                "{id}"
            );
            assert_eq!(b.fingerprint(), a.fingerprint(), "{id}");
            rollbacks += usize::from(op == 2);
            refusals += usize::from(expected.0.contains("Err("));
            calls += 1;
        }
    }
    println!("{calls} index calls {refusals} refusals {rollbacks} rollback requests");
}
