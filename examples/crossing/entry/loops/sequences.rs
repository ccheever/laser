//! @ref LLP 0049.017.012.002#consecutive-ranges-in-one-entry
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::{hint::black_box, time::Instant};
mod batches;
mod intrinsic;
mod workload;
use batches::*;
use workload::*;

#[allow(dead_code)]
mod w {
    include!(concat!(env!("OUT_DIR"), "/traverse/traverse.rs"));
}
use w::Results;
type Edit = w::LaserMutSlice<u32>;
type View = w::LaserSlice<u32>;
type Procedure = unsafe extern "C" fn(Edit, *mut Results) -> u32;

unsafe extern "C" {
    fn exchange_traverse(x: Edit, out: *mut Results) -> u32;
    fn pipeline_traverse(x: Edit, out: *mut Results) -> u32;
    fn cascade_traverse(x: Edit, out: *mut Results) -> u32;
    #[cfg(tuned)]
    fn external16(x: Edit, out: *mut Results) -> u32;
    #[cfg(tuned)]
    fn external3(x: Edit, out: *mut u32) -> u32;
    #[cfg(tuned)]
    fn tuned_calibrate(x: Edit, out: *mut u32) -> u32;
    fn calibrate_calibrate(x: Edit, out: *mut u32) -> u32;
    fn top_integrate(x: Edit, out: *mut u32) -> u32;
    fn stride_integrate(x: Edit, out: *mut u32) -> u32;
    fn laser_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn dispatch_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn stair_score(x: View, bias: u32, out: *mut u32) -> u32;
}

#[inline(always)]
fn passes(x: &mut [u32], width: usize) -> (u32, u32) {
    let a = advance(x, false).0;
    let b = if width == 8 && x.len() >= 8 {
        intrinsic::fold8(x, a)
    } else if width == 16 && x.len() >= 8 {
        intrinsic::fold16::<true>(x, a)
    } else {
        score(x, a)
    };
    (a, b)
}

#[cfg_attr(not(external_control), inline(never))]
#[cfg_attr(external_control, inline(always))]
unsafe extern "C" fn rust<const WIDTH: usize>(x: Edit, out: *mut Results) -> u32 {
    let cells = unsafe { std::slice::from_raw_parts_mut(x.ptr, x.len as usize) };
    let (position, score) = passes(cells, WIDTH);
    unsafe { out.write(Results { position, score }) };
    0
}

#[inline(always)]
fn once(x: &mut [u32], f: Procedure) -> (u32, u32) {
    let mut out = Results::default();
    assert_eq!(unsafe { f(edit(x), &mut out) }, 0);
    (out.position, out.score)
}

#[inline(always)]
fn twice(
    x: &mut [u32],
    w: unsafe extern "C" fn(Edit, *mut u32) -> u32,
    r: unsafe extern "C" fn(View, u32, *mut u32) -> u32,
) -> (u32, u32) {
    let (mut a, mut b) = (0, 0);
    assert_eq!(unsafe { w(edit(x), &mut a) }, 0);
    assert_eq!(unsafe { r(view(x), a, &mut b) }, 0);
    (a, b)
}

// Force the scalar memory event order as a diagnostic. Ordinary
// optimized Rust remains free to move non-volatile accesses.
#[inline(never)]
unsafe extern "C" fn ordered(x: Edit, out: *mut Results) -> u32 {
    let (mut v, mut position) = (0u32, 0u32);
    unsafe {
        for i in 0..x.len as usize {
            let p = x.ptr.add(i);
            v = v.wrapping_add(p.read_volatile());
            position = position.wrapping_add(v);
            p.write_volatile(position);
        }
        let mut score = position;
        for i in 0..x.len {
            let item = x.ptr.add(i as usize).read_volatile();
            if item != 0 {
                score = score.wrapping_add(item ^ i);
            }
        }
        out.write(Results { position, score });
    }
    0
}

#[inline(always)]
fn adjust(x: &mut [u32], fused: bool) -> u32 {
    let bias = x.iter().copied().fold(0u32, u32::wrapping_add);
    let mut value = bias;
    for (i, item) in x.iter_mut().enumerate() {
        *item ^= bias;
        if fused {
            value = value.wrapping_add(*item ^ i as u32);
        }
    }
    if !fused {
        for (i, item) in x.iter().enumerate() {
            value = value.wrapping_add(*item ^ i as u32);
        }
    }
    value
}

#[cfg(external_control)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn external16(x: Edit, out: *mut Results) -> u32 {
    unsafe { rust::<16>(x, out) }
}

#[cfg_attr(external_control, unsafe(export_name = "external3"))]
#[inline(never)]
unsafe extern "C" fn three(x: Edit, out: *mut u32) -> u32 {
    let cells = unsafe { std::slice::from_raw_parts_mut(x.ptr, x.len as usize) };
    unsafe { out.write(adjust(cells, false)) };
    0
}

#[inline(always)]
fn scalar(x: &mut [u32], f: unsafe extern "C" fn(Edit, *mut u32) -> u32) -> (u32, u32) {
    let mut y = 0;
    assert_eq!(unsafe { f(edit(x), &mut y) }, 0);
    (0, y)
}

const ARMS: &[&str] = &[
    "traverse", "exchange", "pipeline", "cascade", "two", "dispatch", "stair", "ordered", "abi",
    "abi8", "abi16", "rust", "inline16", "fused", "fused4", "repeat",
];

fn measure<const CHECK: bool>(
    id: &str,
    data: &mut [u32],
    batch: Batch<'_, CHECK>,
    _: bool,
) -> (u128, u64) {
    match id {
        "traverse" => run(data, batch, |x| once(x, w::traverse_traverse)),
        "exchange" => run(data, batch, |x| once(x, exchange_traverse)),
        "pipeline" => run(data, batch, |x| once(x, pipeline_traverse)),
        "cascade" | "repeat" => run(data, batch, |x| once(x, cascade_traverse)),
        "two" => run(data, batch, |x| twice(x, top_integrate, laser_score)),
        "dispatch" => run(data, batch, |x| twice(x, stride_integrate, dispatch_score)),
        "stair" => run(data, batch, |x| twice(x, stride_integrate, stair_score)),
        #[cfg(tuned)]
        "external16" => run(data, batch, |x| once(x, external16)),
        #[cfg(tuned)]
        "external3" => run(data, batch, |x| scalar(x, external3)),
        #[cfg(tuned)]
        "tuned" => run(data, batch, |x| scalar(x, tuned_calibrate)),
        "calibrate" => run(data, batch, |x| scalar(x, calibrate_calibrate)),
        "three" => run(data, batch, |x| scalar(x, three)),
        "inline3" => run(data, batch, |x| (0, adjust(x, false))),
        "fused3" => run(data, batch, |x| (0, adjust(x, true))),
        "ordered" => run(data, batch, |x| once(x, ordered)),
        "abi8" => run(data, batch, |x| once(x, rust::<8>)),
        "abi" => run(data, batch, |x| once(x, rust::<0>)),
        "abi16" => run(data, batch, |x| once(x, rust::<16>)),
        "rust" => run(data, batch, |x| passes(x, 0)),
        "inline16" => run(data, batch, |x| passes(x, 16)),
        "fused" => run(data, batch, |x| advance(x, true)),
        "fused4" => run(data, batch, intrinsic::fused4),
        _ => unreachable!(),
    }
}

fn check() {
    let mut cases = vec![vec![], vec![1], vec![1, 1], vec![u32::MAX; 17]];
    for n in (0..=66).chain([127, 128, 129, 255, 256, 257, 4095, 4096, 4097]) {
        for pct in [0, 1, 50, 99, 100] {
            for seed in [1, 784455, 0xffff_ffff] {
                cases.push(input(n, pct, seed));
            }
        }
    }
    for name in ["traverse", "calibrate"] {
        let file = std::path::Path::new(file!()).with_file_name(format!("{name}.lsrk"));
        let (g, _) = laser_ir::load_k_selection(&file).unwrap();
        assert!(g.diagnostics.is_empty() && g.modules.iter().all(|m| !m.has_errors()));
        let module = g.modules.iter().find(|m| m.name == name).unwrap();
        for row in &cases {
            let mut args = [val(row)];
            let result =
                PilotState::new_program(module, &g.modules, 1000000).eval_fn(name, &mut args);
            let mut expected = row.clone();
            let mut padded = vec![0xa3a3a3a3; row.len() + 2];
            let work = &mut padded[1..row.len() + 1];
            if name == "traverse" {
                let (a, b) = advance(&mut expected, true);
                if row == &[1, 1] {
                    assert_eq!((&expected[..], a, b), (&[1, 3][..], 3, 6));
                }
                assert_eq!(
                    result,
                    ExecOutcome::Return(Val::Record(
                        module.records[0].id,
                        vec![Val::Int(a.into()), Val::Int(b.into())]
                    ))
                );
                for f in [
                    w::traverse_traverse as Procedure,
                    exchange_traverse,
                    pipeline_traverse,
                    cascade_traverse,
                ] {
                    work.copy_from_slice(row);
                    let mut actual = Results {
                        position: !a,
                        score: !b,
                    };
                    assert_eq!(unsafe { f(edit(work), &mut actual) }, 0);
                    assert_eq!((actual.position, actual.score), (a, b));
                    assert_eq!(work, expected);
                }
            } else {
                let sum = row.iter().copied().fold(0u32, u32::wrapping_add);
                let mut out = sum;
                for (i, x) in expected.iter_mut().enumerate() {
                    *x ^= sum;
                    out = out.wrapping_add(*x ^ i as u32);
                }
                assert_eq!(result, ExecOutcome::Return(Val::Int(out.into())));
                work.copy_from_slice(row);
                let mut got = !out;
                assert_eq!(unsafe { calibrate_calibrate(edit(work), &mut got) }, 0);
                assert_eq!(got, out);
                assert_eq!(work, expected);
                #[cfg(tuned)]
                {
                    work.copy_from_slice(row);
                    let mut got = !out;
                    assert_eq!(unsafe { tuned_calibrate(edit(work), &mut got) }, 0);
                    assert_eq!(got, out);
                    assert_eq!(work, expected);
                }
            }
            assert_eq!(args[0], val(&expected));
            assert_eq!((padded[0], padded[row.len() + 1]), (0xa3a3a3a3, 0xa3a3a3a3));
        }
        eprintln!("{name} {} cases", cases.len());
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() != Some("--time") {
        return check();
    }
    println!("n,pct,mode,round,arm,ns");
    for n in [0usize, 7, 8, 9, 15, 16, 17, 257, 4096] {
        let mut arms = ARMS.to_vec();
        if cfg!(tuned) {
            arms.push("external16");
        }
        bench(n, "ranges", arms, |x| advance(x, true), measure, measure);
        let mut choices = vec!["calibrate", "three", "inline3", "fused3"];
        if cfg!(tuned) {
            choices.extend(["tuned", "external3"]);
        }
        bench(
            n,
            "calibration",
            choices,
            |x| (0, adjust(x, true)),
            measure,
            measure,
        );
    }
}
