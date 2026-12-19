//! @ref LLP 0049.017.012.002#independent-edits-under-a-single-loan
use laser_pilot::{ExecOutcome, PilotState, Val};
#[cfg(external_control)]
use std::arch::aarch64::*;
use std::{hint::black_box, time::Instant};
mod batches;
mod calibration;
#[allow(dead_code)]
mod workload;
use batches::*;
use calibration::*;
use workload::*;
#[allow(dead_code)]
mod w {
    include!(concat!(env!("OUT_DIR"), "/calibrate/calibrate.rs"));
}
type Edit = w::LaserMutSlice<u32>;
type View = w::LaserSlice<u32>;
type Entry = unsafe extern "C" fn(Edit, *mut u32) -> u32;

unsafe extern "C" {
    fn tuned_calibrate(x: Edit, out: *mut u32) -> u32;
    #[link_name = "queued_commute2_cells_calibrate"]
    fn queued_calibrate(x: Edit, out: *mut u32) -> u32;
    #[link_name = "packed_commute2_cells_calibrate"]
    fn packed_calibrate(x: Edit, out: *mut u32) -> u32;
    #[link_name = "quarter_commute2_cells_calibrate"]
    fn quarter_calibrate(x: Edit, out: *mut u32) -> u32;
    #[link_name = "stream_commute2_cells_calibrate"]
    fn stream_calibrate(x: Edit, out: *mut u32) -> u32;
    fn external3(x: Edit, out: *mut u32) -> u32;
    fn neon8(x: Edit, out: *mut u32) -> u32;
    fn neon16(x: Edit, out: *mut u32) -> u32;
}

// Match vector widths, independent sums, pass boundaries and tails.
// The optimizer can still choose instructions and change the schedule.
#[cfg(external_control)]
unsafe fn matched<const WIDTH: usize>(view: Edit, out: *mut u32) -> u32 {
    unsafe {
        let x = std::slice::from_raw_parts_mut(view.ptr, view.len as usize);
        let p = x.as_mut_ptr();
        let mut bias = fold(x, false);
        let mask = vdupq_n_u32(bias);
        let mut i = 0;
        while i + WIDTH <= x.len() {
            let a = vld1q_u32(p.add(i));
            let b = vld1q_u32(p.add(i + 4));
            if WIDTH == 16 {
                let c = vld1q_u32(p.add(i + 8));
                let d = vld1q_u32(p.add(i + 12));
                vst1q_u32(p.add(i), veorq_u32(a, mask));
                vst1q_u32(p.add(i + 4), veorq_u32(b, mask));
                vst1q_u32(p.add(i + 8), veorq_u32(c, mask));
                vst1q_u32(p.add(i + 12), veorq_u32(d, mask));
            } else {
                vst1q_u32(p.add(i), veorq_u32(a, mask));
                vst1q_u32(p.add(i + 4), veorq_u32(b, mask));
            }
            i += WIDTH;
        }
        if i + 8 <= x.len() {
            let a = vld1q_u32(p.add(i));
            let b = vld1q_u32(p.add(i + 4));
            vst1q_u32(p.add(i), veorq_u32(a, mask));
            vst1q_u32(p.add(i + 4), veorq_u32(b, mask));
            i += 8;
        }
        for v in &mut x[i..] {
            *v ^= bias;
        }
        bias = bias.wrapping_add(fold(x, true));
        out.write(bias);
    }
    0
}

#[cfg(external_control)]
#[inline(always)]
unsafe fn fold(x: &[u32], indexed: bool) -> u32 {
    unsafe {
        let mut acc = [vdupq_n_u32(0); 4];
        let mut index = std::array::from_fn::<_, 4, _>(|j| {
            let k = 4 * j as u32;
            vld1q_u32([k, k + 1, k + 2, k + 3].as_ptr())
        });
        let mut i = 0;
        while i + 16 <= x.len() {
            for j in 0..4 {
                let mut a = vld1q_u32(x.as_ptr().add(i + 4 * j));
                if indexed {
                    a = veorq_u32(a, index[j]);
                    index[j] = vaddq_u32(index[j], vdupq_n_u32(16));
                }
                acc[j] = vaddq_u32(acc[j], a);
            }
            i += 16;
        }
        for j in 0..2 {
            acc[j] = vaddq_u32(acc[j], acc[j + 2]);
        }
        if i + 8 <= x.len() {
            for j in 0..2 {
                let a = vld1q_u32(x.as_ptr().add(i + 4 * j));
                acc[j] = vaddq_u32(acc[j], if indexed { veorq_u32(a, index[j]) } else { a });
            }
            i += 8;
        }
        let mut sum = vaddvq_u32(vaddq_u32(acc[0], acc[1]));
        for (j, &v) in x.iter().enumerate().skip(i) {
            sum = sum.wrapping_add(if indexed { v ^ j as u32 } else { v });
        }
        sum
    }
}

#[cfg(external_control)]
#[unsafe(export_name = "neon8")]
pub unsafe extern "C" fn eight(x: Edit, out: *mut u32) -> u32 {
    unsafe { matched::<8>(x, out) }
}
#[cfg(external_control)]
#[unsafe(export_name = "neon16")]
pub unsafe extern "C" fn sixteen(x: Edit, out: *mut u32) -> u32 {
    unsafe { matched::<16>(x, out) }
}

const CALLS: &[(&str, Entry)] = &[
    ("calibrate", w::calibrate_calibrate),
    ("tuned", tuned_calibrate),
    ("queued", queued_calibrate),
    ("packed", packed_calibrate),
    ("stream", stream_calibrate),
    ("quarter", quarter_calibrate),
    ("again", stream_calibrate),
    ("external3", external3),
    ("three", three),
    ("neon8", neon8),
    ("neon16", neon16),
];

fn measure<const CHECK: bool>(
    id: &str,
    data: &mut [u32],
    batch: Batch<'_, CHECK>,
    _: bool,
) -> (u128, u64) {
    match id {
        "inline3" => run(data, batch, |x| (0, adjust(x, false))),
        "fused3" => run(data, batch, |x| (0, adjust(x, true))),
        "calibrate" => run(data, batch, |x| scalar(x, w::calibrate_calibrate)),
        "tuned" => run(data, batch, |x| scalar(x, tuned_calibrate)),
        "queued" => run(data, batch, |x| scalar(x, queued_calibrate)),
        "packed" => run(data, batch, |x| scalar(x, packed_calibrate)),
        "quarter" => run(data, batch, |x| scalar(x, quarter_calibrate)),
        "stream" | "again" => run(data, batch, |x| scalar(x, stream_calibrate)),
        "external3" => run(data, batch, |x| scalar(x, external3)),
        "three" => run(data, batch, |x| scalar(x, three)),
        "neon8" => run(data, batch, |x| scalar(x, neon8)),
        "neon16" => run(data, batch, |x| scalar(x, neon16)),
        _ => unreachable!(),
    }
}

fn check() {
    let file = std::path::Path::new(file!()).with_file_name("calibrate.lsrk");
    let (g, _) = laser_ir::load_k_selection(&file).unwrap();
    assert!(g.diagnostics.is_empty() && g.modules.iter().all(|m| !m.has_errors()));
    let module = g.modules.iter().find(|m| m.name == "calibrate").unwrap();
    let mut cases = vec![vec![1], vec![1, 1], vec![u32::MAX; 17]];
    for n in (0..=66).chain([127, 128, 129, 255, 256, 257, 4095, 4096, 4097]) {
        for pct in [0, 1, 50, 99, 100] {
            for seed in [1, 784455, 0xffff_ffff] {
                cases.push(input(n, pct, seed));
            }
        }
    }
    for row in &cases {
        let mut expected = row.clone();
        let sum = expected.iter().copied().fold(0u32, u32::wrapping_add);
        let mut out = sum;
        for (i, v) in expected.iter_mut().enumerate() {
            *v ^= sum;
            out = out.wrapping_add(*v ^ i as u32);
        }
        let mut args = [val(row)];
        assert_eq!(
            PilotState::new_program(module, &g.modules, 1000000).eval_fn("calibrate", &mut args),
            ExecOutcome::Return(Val::Int(out.into()))
        );
        assert_eq!(args[0], val(&expected));
        for &(name, f) in CALLS {
            let mut work = vec![0xa3a3a3a3; row.len() + 2];
            let x = &mut work[1..row.len() + 1];
            x.copy_from_slice(row);
            let mut result = !out;
            assert_eq!(unsafe { f(edit(x), &mut result) }, 0, "{name}");
            assert_eq!(result, out, "{name}");
            assert_eq!(x, expected, "{name}");
            assert_eq!((work[0], work[row.len() + 1]), (0xa3a3a3a3, 0xa3a3a3a3));
        }
    }
    eprintln!("calibration edits {} cases", cases.len());
}

fn main() {
    if std::env::args().nth(1).as_deref() != Some("--time") {
        return check();
    }
    println!("n,pct,mode,round,arm,ns");
    for n in [0, 7, 8, 9, 15, 16, 17, 257, 4096, 16777216] {
        let mut arms = CALLS.iter().map(|p| p.0).collect::<Vec<_>>();
        arms.extend(["inline3", "fused3"]);
        bench(n, "edits", arms, |x| (0, adjust(x, true)), measure, measure);
    }
}
