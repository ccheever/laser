// Seeded, generated WebAssembly modules for the K engine (R11).
//
// Each case is a type-directed random module (control flow, calls,
// call_indirect, memory, bulk, table, reference, numeric and conversion
// operators, traps and fuel exhaustion), byte-mutated in a fifth of the
// cases so the validator's messages are exercised too. For every case:
//   * the stock crate's Module::compile refusal equals K's wb_compile;
//   * the stock crate's Batch (fresh evaluation, retained replays) gives
//     the same replies and refusals as K's wb_evaluate driven the same way;
//   * wasmi's fuel left after every evaluation equals K's.
// The first differing input is printed as hex and the run fails.
//
// Usage: wasm_inputs <cases> <seed>. Reinterpretation and float stores
// expose NaN bits, which K reproduces as wasmi computes them on x86-64.
// Elsewhere the sign and payload of a NaN are a property of the host's
// floating point (WORKAROUNDS R4), so off x86-64 the generator leaves out
// the operators that expose them and NaN results compare by class.
use exact_plan::Value;
use exact_web_bake::{Module, Work};
include!(concat!(env!("WB_DIR"), "/abi/wb.rs"));

const FUEL: u64 = 10_000_000;
static NAN_PROBES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const I32: u8 = 0x7f;
const I64: u8 = 0x7e;
const F32: u8 = 0x7d;
const F64: u8 = 0x7c;
const FUNCREF: u8 = 0x70;
const EXTERNREF: u8 = 0x6f;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next() % n }
    }
    fn chance(&mut self, n: u64, d: u64) -> bool {
        self.below(d) < n
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[self.below(xs.len() as u64) as usize]
    }
}

fn uleb(b: &mut Vec<u8>, mut x: u64) {
    loop {
        let byte = (x & 127) as u8;
        x >>= 7;
        if x == 0 {
            b.push(byte);
            return;
        }
        b.push(byte | 128);
    }
}
fn sleb(b: &mut Vec<u8>, mut x: i64) {
    loop {
        let byte = (x & 127) as u8;
        x >>= 7;
        let done = (x == 0 && byte & 64 == 0) || (x == -1 && byte & 64 != 0);
        b.push(if done { byte } else { byte | 128 });
        if done {
            return;
        }
    }
}
fn section(m: &mut Vec<u8>, id: u8, body: &[u8]) {
    m.push(id);
    uleb(m, body.len() as u64);
    m.extend_from_slice(body);
}
fn name(b: &mut Vec<u8>, s: &str) {
    uleb(b, s.len() as u64);
    b.extend_from_slice(s.as_bytes());
}

include!("wasm_inputs/generate.rs");
include!("wasm_inputs/drive.rs");

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cases: u64 = args.get(1).map_or(1_000_000, |s| s.parse().unwrap());
    let seed: u64 = args.get(2).map_or(0x7762_6578_6563_0001, |s| s.parse().unwrap());
    let bits = cfg!(target_arch = "x86_64");
    let mut r = Rng(seed);
    let names = ["countLetters", "a", "", "q\u{301}", "十"];
    // valid, invalid, replied, refused-at-run, fuel-compared evaluations,
    // normalized store ids
    let mut counts = [0u64; 6];
    let mut kinds = std::collections::BTreeMap::<String, u64>::new();
    for case in 0..cases {
        let mut wasm = module(&mut r, bits);
        if r.chance(1, 5) {
            mutate(&mut r, &mut wasm);
        }
        let n = 1 + r.below(3) as usize;
        let inputs: Vec<Vec<u8>> = (0..n)
            .map(|_| Value::record(vec![Value::str(r.pick(&names)), Value::list(vec![])]).to_bytes())
            .collect();
        let mut want = stock(&wasm, &inputs);
        let mut kfuel = Vec::new();
        let mut got = k_run(&wasm, &inputs, &mut kfuel);
        let mut wfuel = Vec::new();
        let compiled = !matches!(want.first(), Some(Outcome::Refused(_, _, None)));
        if compiled {
            wfuel = wasmi_fuel(&wasm, &inputs);
        }
        let mut norm = false;
        for o in want.iter_mut().chain(got.iter_mut()) {
            norm |= normalize(o);
        }
        counts[5] += norm as u64;
        counts[usize::from(!compiled)] += 1;
        for o in &want {
            match o {
                Outcome::Reply(_) => counts[2] += 1,
                Outcome::Refused(_, _, Some(_)) => counts[3] += 1,
                _ => {}
            }
        }
        counts[4] += wfuel.len() as u64;
        if let Ok(pat) = std::env::var("WB_SHOW") {
            if format!("{want:?}").contains(&pat) {
                eprintln!("wasm {}", hex(&wasm));
                std::process::exit(0);
            }
        }
        if let Some(Outcome::Refused(_, d, _)) = want.last() {
            // Message kinds without their offsets and numbers.
            let k: String = d.split(" (at offset").next().unwrap().chars().filter(|c| !c.is_ascii_digit()).take(90).collect();
            *kinds.entry(k).or_default() += 1;
        }
        let same = want == got && (!compiled || wfuel == kfuel);
        if !same {
            let report = format!(
                "case {case} seed {seed}: first differing input\nwasm {}\ninputs {:?}\nstock {want:?}\nk     {got:?}\nwasmi fuel {wfuel:?}\nk fuel     {kfuel:?}",
                hex(&wasm),
                inputs.iter().map(|i| hex(i)).collect::<Vec<_>>()
            );
            eprintln!("{report}");
            std::process::exit(1);
        }
    }
    if std::env::var("WB_KINDS").is_ok() {
        let mut v: Vec<_> = kinds.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1));
        for (k, n) in v {
            eprintln!("{n:>8} {k}");
        }
    }
    println!("{}", serde_json::json!({"cases": cases, "seed": seed, "valid": counts[0], "invalid": counts[1], "replies": counts[2], "run_refusals": counts[3], "fuel_points": counts[4], "store_ids_normalized": counts[5], "nan_bits_compared": bits, "nan_probes": NAN_PROBES.load(std::sync::atomic::Ordering::Relaxed)}));
}
