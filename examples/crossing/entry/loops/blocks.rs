//! @ref LLP 0049.017.012.000#independently-checked-labels
//! Direct calls from a shared loop, including same-crate inline Rust.
use super::*;

use super::batches::*;

#[inline(always)]
fn seed(x: &mut [u32], chain: bool, w: Write) -> u32 {
    let mut out = 17;
    if chain {
        assert_eq!(unsafe { w(edit(x), &mut out) }, 0);
    }
    out
}

#[inline(always)]
fn pair<const CHECK: bool>(
    data: &mut [u32],
    lens: Batch<'_, CHECK>,
    chain: bool,
    w: Write,
    r: Read,
) -> (u128, u64) {
    run(data, lens, |x| {
        let a = seed(x, chain, w);
        let mut b = 0;
        assert_eq!(unsafe { r(view(x), a, &mut b) }, 0);
        (a, b)
    })
}

fn measure_block<const CHECK: bool>(
    arm: &str,
    data: &mut [u32],
    lens: Batch<'_, CHECK>,
    chain: bool,
) -> (u128, u64) {
    match arm {
        "stair" => pair(data, lens, chain, stride_integrate, stair_score),
        "intrinsic16" => pair(data, lens, chain, stride_integrate, intrinsic::score16),
        "dispatch" => pair(data, lens, chain, stride_integrate, dispatch_score),
        "duo" => pair(data, lens, chain, stride_integrate, duo_score),
        "ramp" => pair(data, lens, chain, stride_integrate, ramp_score),
        "peeled" => pair(data, lens, chain, stride_integrate, peeled_score),
        "alternate" => pair(data, lens, chain, alternate_integrate, dispatch_score),
        "intrinsic" => pair(data, lens, chain, stride_integrate, intrinsic::score),
        "same" => pair(data, lens, chain, stride_integrate, iterator_read),
        "inline8" => run(data, lens, |x| {
            let a = seed(x, chain, stride_integrate);
            (
                a,
                if x.len() < 8 {
                    score(x, a)
                } else {
                    intrinsic::fold8(x, a)
                },
            )
        }),
        "inline16" => run(data, lens, |x| {
            let a = seed(x, chain, stride_integrate);
            (
                a,
                if x.len() < 8 {
                    score(x, a)
                } else {
                    intrinsic::fold16::<true>(x, a)
                },
            )
        }),
        "rust" => run(data, lens, |x| {
            let a = if chain { advance(x, false).0 } else { 17 };
            (a, score(x, a))
        }),
        "fused4" => run(data, lens, intrinsic::fused4),
        "fused" => run(data, lens, |x| advance(x, true)),
        _ => unreachable!(),
    }
}

pub(super) fn trial() {
    println!("n,pct,mode,round,arm,ns");
    for n in [0usize, 7, 8, 9, 15, 16, 17, 257, 4096] {
        for chain in [false, true] {
            let mode = if chain { "chain" } else { "reader" };
            let mut arms = vec![
                "dispatch",
                "stair",
                "intrinsic16",
                "duo",
                "ramp",
                "peeled",
                "intrinsic",
                "same",
                "inline8",
                "inline16",
                "rust",
            ];
            if chain {
                arms.extend(["alternate", "fused", "fused4"]);
            }
            bench(
                n,
                mode,
                arms,
                |x| advance(x, true),
                measure_block,
                measure_block,
            );
        }
    }
}
