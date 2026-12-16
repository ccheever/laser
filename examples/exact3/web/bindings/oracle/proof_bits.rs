// Test the proof at its callback boundary. A successful callback provides
// both numbers. A refusal must win over every later writer.
use std::rc::Rc;
mod k {
    include!(env!("BINDINGS"));
}
include!(concat!(env!("TMPDIR"), "/proof_ref.rs"));

type Proof = Result<Rc<[f64]>, Refusal>;
struct Sources(Vec<Result<[f64; 2], Refusal>>);
impl Sources {
    fn arms(&self, i: u64) -> Result<[f64; 2], Refusal> {
        self.0[i as usize]
    }
}

fn main() {
    let special = [
        -0.0f64,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        0.0,
    ]
    .map(f64::to_bits);
    let mut seed = 0xa788_d93b_52aa_acb9u64;
    let mut seen = [[false; 6]; 3];
    let (mut count, mut refused) = (0, 0);
    let mut sources = Sources(Vec::new());
    let stores = (0..20u64).collect::<Vec<_>>();
    let mut facts = Vec::new();
    for i in 0..1_000_000 {
        let mut generate = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let r = generate();
        let len = if i < 216 { 1 } else { 1 + (r % 20) as usize };
        let initial = if i < 216 { special[i % 6] } else { r };
        facts.clear();
        facts.push(initial);
        sources.0.clear();
        for j in 0..len {
            let a = if i < 216 {
                special[i / 6 % 6]
            } else {
                generate()
            };
            let b = if i < 216 {
                special[i / 36]
            } else if j % 4 == 2 {
                a
            } else {
                generate()
            };
            let code = if i < 216 || (a & 31) > 1 {
                0
            } else {
                1 + (a & 1)
            };
            sources.0.push(match code {
                0 => Ok([f64::from_bits(a), f64::from_bits(b)]),
                1 => Err(Refusal::Writer),
                _ => Err(Refusal::Arms),
            });
            facts.extend([code, a, b]);
            for (k, word) in [initial, a, b].into_iter().enumerate() {
                if let Some(idx) = special.iter().position(|v| *v == word) {
                    seen[k][idx] = true
                }
            }
        }
        let expected = proof_ref(f64::from_bits(initial), &stores[..len], &sources);
        let mut step = [0u64; 16];
        let mut dst = [0u64; 16];
        let n = k::web_binding_stops_read(0, &facts, &mut dst).unwrap();
        let m = k::web_bindings_stop_next(0, len as u32, &facts, &mut step).unwrap();
        assert_eq!(m, n, "{i} {facts:x?}");
        match expected {
            Ok(values) => {
                assert_eq!(n, values.len() as i32, "{i} {facts:x?}");
                for (j, x) in values.iter().enumerate() {
                    assert_eq!(
                        (dst[j], step[j]),
                        (x.to_bits(), x.to_bits()),
                        "{i} {facts:x?}"
                    );
                }
            }
            Err(e) => {
                refused += 1;
                assert_eq!(n, -1 - e as i32, "{i} {facts:x?}");
            }
        }
        count += 1;
    }
    assert!(seen.iter().flatten().all(|v| *v));
    println!("{count} {refused}");
}
