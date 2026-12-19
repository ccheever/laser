//! @ref LLP 0049.017.013.002#revised-evidence
use laser_ir::IrModule;
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::hint::black_box;
use std::time::Instant;
mod control;
include!(concat!(env!("OUT_DIR"), "/independent.rs"));
use control::Edit;
include!(concat!(env!("OUT_DIR"), "/caller.rs"));

unsafe extern "C" {
    fn rust_brighten(x: Edit, bias: u32, out: *mut u32) -> u32;
    fn rust_sweep(x: Edit, seed: u32, out: *mut u32) -> u32;
}

#[derive(Eq, PartialEq, Debug)]
struct Visit(usize, usize, u32, u32, u32);

fn view(row: &[u32]) -> Val {
    Val::Slice(row.iter().map(|x| Val::Int((*x).into())).collect())
}

fn eval(name: &str, args: &mut [Val], modules: &[IrModule]) -> u32 {
    let m = modules.iter().find(|m| m.name == name).unwrap();
    let mut state = PilotState::new_program(m, modules, 2_000_000);
    let ExecOutcome::Return(Val::Int(n)) = state.eval_fn(name, args) else {
        panic!("pilot {name}")
    };
    n.try_into().unwrap()
}

const K: u8 = 0;
const ABI: u8 = 1;
const INLINE: u8 = 2;
const TRACE: u8 = 3;
const PILOT: u8 = 4;
const SWAP: u8 = 5;
const NATIVE: u8 = 6;
const TUNED: u8 = 7;

#[inline(always)]
fn invoke<const M: u8, const ID: usize>(
    rows: &mut [&mut [u32]],
    root: usize,
    v: u32,
    log: &mut Vec<Visit>,
    modules: &[IrModule],
) -> u32 {
    let row = &mut *rows[root];
    let len = u32::try_from(row.len()).unwrap();
    let mut result = 0;
    match M {
        PILOT => {
            let mut args = [view(row), Val::Int(v.into())];
            result = eval(["brighten", "sweep"][ID], &mut args, modules);
            let Val::Slice(words) = &args[0] else {
                panic!()
            };
            assert_eq!(words.len(), row.len());
            for (x, w) in row.iter_mut().zip(words) {
                let Val::Int(n) = w else { panic!() };
                *x = (*n).try_into().unwrap();
            }
        }
        INLINE => {
            result = if ID == 0 {
                control::brighten(row, v)
            } else {
                control::sweep(row, v)
            }
        }
        ABI | TRACE | K | SWAP => {
            // Mutate only the resolved symbol, leaving the requested ID intact.
            let actual = if M == SWAP { 1 - ID } else { ID };
            let target = match (M == ABI, actual) {
                (true, 0) => rust_brighten,
                (true, 1) => rust_sweep,
                (false, 0) => selected0,
                (false, 1) => selected1,
                _ => unreachable!(),
            };
            let x = Edit {
                ptr: row.as_mut_ptr(),
                len,
            };
            assert_eq!(unsafe { target(x, v, &mut result) }, 0);
        }
        _ => unreachable!(),
    }
    if M == TRACE || M == PILOT || M == SWAP {
        log.push(Visit(ID, root, len, v, result));
    }
    result
}

fn row(n: usize, seed: u32) -> Vec<u32> {
    let mut s = seed;
    let mut x = vec![0xacca; n + 2];
    for v in &mut x[1..=n] {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        *v = if seed == 0 { 0 } else { s };
    }
    x
}

fn check() {
    let path = std::env::args().nth(1).unwrap();
    let (g, _) = laser_ir::load_k_selection(std::path::Path::new(&path)).unwrap();
    assert!(g.diagnostics.is_empty() && g.modules.iter().all(|m| !m.has_errors()));
    let modules = &g.modules;
    let mut cases = 0;
    let mut detected = 0;
    for (a, b) in (0..=21).map(|i| (i, 21 - i)).chain([
        (0, 0),
        (1, 1),
        (0, 4096),
        (4097, 0),
        (257, 257),
        (257, 4096),
    ]) {
        for (seed, mode) in [
            (0, 0),
            (0, 1),
            (1, 0),
            (1, 17),
            (u32::MAX, 0),
            (u32::MAX, u32::MAX),
        ] {
            let original = [row(a, seed), row(b, seed.wrapping_mul(83))];
            let mut args = [
                view(&original[0][1..=a]),
                view(&original[1][1..=b]),
                Val::Int(seed.into()),
                Val::Int(mode.into()),
            ];
            let result = eval(CALLER, &mut args[..INPUTS], modules);
            let mut reference = Vec::new();
            for method in [PILOT, TRACE, K, ABI, INLINE, NATIVE, TUNED, SWAP] {
                let [mut x, mut y] = original.clone();
                let rows = &mut [&mut x[1..=a], &mut y[1..=b]];
                let mut log = Vec::new();
                let value = match method {
                    PILOT => oracle::<PILOT>(rows, seed, mode, &mut log, modules),
                    TRACE => client::<TRACE>(rows, seed, mode, &mut log, modules),
                    K => client::<K>(rows, seed, mode, &mut log, modules),
                    ABI => client::<ABI>(rows, seed, mode, &mut log, modules),
                    INLINE => client::<INLINE>(rows, seed, mode, &mut log, modules),
                    NATIVE => independent::<false>(rows, seed, mode),
                    TUNED => independent::<true>(rows, seed, mode),
                    _ => client::<SWAP>(rows, seed, mode, &mut log, modules),
                };
                if method == SWAP {
                    detected += usize::from(
                        log != reference
                            || value != result
                            || view(rows[0]) != args[0]
                            || view(rows[1]) != args[1],
                    );
                    continue;
                }
                assert_eq!(value, result);
                assert_eq!(view(rows[0]), args[0]);
                assert_eq!(view(rows[1]), args[1]);
                assert_eq!([x[0], x[a + 1], y[0], y[b + 1]], [0xacca; 4]);
                if method == TRACE {
                    assert_eq!(log, reference);
                }
                if method == PILOT {
                    reference = log;
                }
            }
            cases += 1;
        }
    }
    assert!(detected > 0);
    println!("{CALLER} cases {cases} bridge differences {detected}");
}

#[inline(never)]
fn run<const M: u8>(
    x: &mut [u32],
    y: &mut [u32],
    sizes: &[(usize, usize, u32, u32)],
) -> (u128, u64) {
    let (mut i, mut j, mut sum) = (0, 0, 0u64);
    let mut log = Vec::new();
    let start = Instant::now();
    for &(a, b, seed, mode) in sizes {
        let rows = &mut [&mut x[i..i + a], &mut y[j..j + b]];
        let z = if M == TUNED {
            independent::<true>(rows, seed, mode)
        } else if M == NATIVE {
            independent::<false>(rows, seed, mode)
        } else {
            client::<M>(rows, seed, mode, &mut log, &[])
        };
        sum += z as u64;
        i += a;
        j += b;
    }
    black_box((&x, &y));
    (start.elapsed().as_nanos(), sum)
}

fn measure() {
    println!("size,round,k,abi,inline,again,native,tuned");
    let mut state = 197u32;
    let mut rng = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    for (n, count) in [(0, 4048), (257, 320), (4096, 20), (16777216, 1)] {
        for r in 0..=21 {
            let mut sizes = (0..count)
                .map(|i| {
                    if n == 0 {
                        // Every length pair in both modes. One of four
                        // repetitions exercises an all-zero history.
                        let pair = i / 2;
                        let seed = if pair < 22 * 23 { 0 } else { rng() | 1 };
                        (pair % 22, (pair / 22) % 23, seed, (i % 2) as u32)
                    } else {
                        (n, n - 1, rng(), ((i + r) % 2) as u32)
                    }
                })
                .collect::<Vec<_>>();
            for i in (1..count).rev() {
                sizes.swap(i, ((rng() >> 8) as usize) % (i + 1));
            }
            let mut x = row(sizes.iter().map(|p| p.0).sum(), rng());
            let mut y = row(sizes.iter().map(|p| p.1).sum(), rng());
            let (mut i, mut j) = (0, 0);
            for &(a, b, seed, _) in &sizes {
                if seed == 0 {
                    x[i..i + a].fill(0);
                    y[j..j + b].fill(0);
                }
                i += a;
                j += b;
            }
            let (mut work, mut other) = (x.clone(), y.clone());
            let (_, expected) = run::<NATIVE>(&mut work, &mut other, &sizes);
            let mut order = [0, 1, 2, 3, 4, 5];
            for i in (1..6).rev() {
                order.swap(i, ((rng() >> 8) as usize) % (i + 1));
            }
            let mut times = [0; 6];
            let (mut a, mut b) = (x.clone(), y.clone());
            for arm in order {
                a.copy_from_slice(&x);
                b.copy_from_slice(&y);
                let f = [
                    run::<K>,
                    run::<ABI>,
                    run::<INLINE>,
                    run::<K>,
                    run::<NATIVE>,
                    run::<TUNED>,
                ][arm];
                let (ns, sum) = f(&mut a, &mut b, black_box(&sizes));
                assert_eq!(sum, expected);
                assert!(a == work && b == other);
                times[arm] = ns;
            }
            if r > 0 {
                println!(
                    "{n},{r},{},{},{},{},{},{}",
                    times[0], times[1], times[2], times[3], times[4], times[5]
                );
            }
        }
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--time") {
        measure()
    } else {
        check()
    }
}
