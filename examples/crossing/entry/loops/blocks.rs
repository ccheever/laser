//! @ref LLP 0049.017.012.000#independently-checked-labels
//! Direct calls from a shared loop, including same-crate inline Rust.
use super::*;

#[inline(always)]
fn score(x: &[u32], seed: u32) -> u32 {
    x.iter().enumerate().fold(seed, |a, (i, &v)| {
        a.wrapping_add(if v == 0 { 0 } else { v ^ i as u32 })
    })
}

#[derive(Clone, Copy)]
struct Batch<'a, const CHECK: bool> {
    lengths: &'a [usize],
    pairs: &'a [(u32, u32)],
}

#[inline(always)]
fn run<const CHECK: bool>(
    data: &mut [u32],
    batch: Batch<'_, CHECK>,
    mut f: impl FnMut(&mut [u32]) -> (u32, u32),
) -> (u128, u64) {
    let mut tail = &mut *data;
    let mut sum = 0u64;
    let start = Instant::now();
    for (j, &len) in batch.lengths.iter().enumerate() {
        let (chunk, rest) = tail.split_at_mut(len);
        tail = rest;
        let (x, y) = f(chunk);
        if CHECK {
            assert_eq!((x, y), batch.pairs[j]);
        }
        sum += x as u64 + y as u64;
    }
    black_box(data);
    (start.elapsed().as_nanos(), sum)
}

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
            let mut state = 4721 + n as u32 + chain as u32;
            // n=0 denotes a permutation of all lengths 0..=16 in equal numbers.
            let mut lengths: Vec<_> = if n == 0 {
                (0..=16).cycle().take(17 * 2048).collect()
            } else {
                vec![n; 262144 / n]
            };
            let mut data = vec![0u32; lengths.iter().sum()];
            for round in 0..=21 {
                shuffle(&mut arms, &mut state);
                if n == 0 {
                    shuffle(&mut lengths, &mut state)
                }
                let mut original: Vec<_> = lengths
                    .iter()
                    .enumerate()
                    .flat_map(|(j, &len)| {
                        input(len, 50, (j as u32).wrapping_mul(0x9e3779b9) ^ round)
                    })
                    .collect();
                let mut reference = original.clone();
                let mut expected = 0u64;
                let mut pairs = Vec::with_capacity(lengths.len());
                let mut rest = &mut reference[..];
                for &k in &lengths {
                    let (x, tail) = rest.split_at_mut(k);
                    rest = tail;
                    let (pos, result) = advance(x, true);
                    let pair = if chain {
                        (pos, result)
                    } else {
                        (17, score(x, 17))
                    };
                    expected += pair.0 as u64 + pair.1 as u64;
                    pairs.push(pair);
                }
                if !chain {
                    original.copy_from_slice(&reference);
                }
                // A checksum cannot distinguish swapped slots or cancelling
                // errors. Check both outputs of every call before timing.
                for &id in &arms {
                    data.copy_from_slice(&original);
                    measure_block(
                        id,
                        &mut data,
                        Batch::<true> {
                            lengths: &lengths,
                            pairs: &pairs,
                        },
                        chain,
                    );
                    assert_eq!(data, reference);
                }
                for &id in &arms {
                    data.copy_from_slice(&original);
                    let (time, sum) = measure_block(
                        id,
                        black_box(&mut data),
                        Batch::<false> {
                            lengths: black_box(&lengths),
                            pairs: &[],
                        },
                        chain,
                    );
                    assert_eq!(expected, sum);
                    assert_eq!(data, reference);
                    if round != 0 {
                        println!("{n},50,{mode},{round},{id},{time}");
                    }
                }
            }
        }
    }
}
