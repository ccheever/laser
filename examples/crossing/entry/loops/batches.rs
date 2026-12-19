//! @ref LLP 0049.017.012.002#consecutive-ranges-in-one-entry
use super::*;

#[inline(always)]
pub(super) fn score(x: &[u32], seed: u32) -> u32 {
    x.iter().enumerate().fold(seed, |a, (i, &v)| {
        a.wrapping_add(if v == 0 { 0 } else { v ^ i as u32 })
    })
}

#[derive(Clone, Copy)]
pub(super) struct Batch<'a, const CHECK: bool> {
    lengths: &'a [usize],
    pairs: &'a [(u32, u32)],
}

#[inline(always)]
pub(super) fn run<const CHECK: bool>(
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

type Measure<const CHECK: bool> = fn(&str, &mut [u32], Batch<'_, CHECK>, bool) -> (u128, u64);

pub(super) fn bench(
    n: usize,
    mode: &str,
    mut arms: Vec<&str>,
    oracle: fn(&mut [u32]) -> (u32, u32),
    checked: Measure<true>,
    measured: Measure<false>,
) {
    let chain = mode != "reader";
    let mut state = 4721 + n as u32 + chain as u32;
    // n=0 denotes a permutation of all lengths 0..=16 in equal numbers.
    let mut lengths: Vec<_> = if n == 0 {
        (0..=16).cycle().take(17 * 2048).collect()
    } else {
        vec![n; (262144 / n).max(1)]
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
            .flat_map(|(j, &len)| input(len, 50, (j as u32).wrapping_mul(0x9e3779b9) ^ round))
            .collect();
        let mut reference = original.clone();
        let mut expected = 0u64;
        let mut pairs = Vec::with_capacity(lengths.len());
        let mut rest = &mut reference[..];
        for &k in &lengths {
            let (x, tail) = rest.split_at_mut(k);
            rest = tail;
            let (pos, result) = oracle(x);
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
            checked(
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
            let (time, sum) = measured(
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
