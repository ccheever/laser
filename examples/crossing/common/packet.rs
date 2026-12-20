//! @ref LLP 0049.017.014#common-frozen-challenges
//! Host oracle. Give authors the contract only. No timing in this file.

fn expect(input: &[u32], cut: usize) -> (u64, Vec<u32>) {
    let mut after = input.to_vec();
    let Some(keys) = input.get(..cut) else {
        return (1 << 32, after);
    };
    let bins = input.len() - cut;
    if let Some(pos) = keys.iter().position(|&key| key as usize >= bins) {
        return ((2 << 32) | pos as u64, after);
    }
    for (i, bin) in after[cut..].iter_mut().enumerate() {
        let hits = keys.iter().filter(|&&key| key as usize == i).count();
        *bin = bin.wrapping_add(hits as u32);
    }
    (0, after)
}

pub fn check(mut call: impl FnMut(&mut [u32], u32) -> u64) -> usize {
    let alphabet = [0, 1, 2, 3, u32::MAX];
    let mut trials = 0;
    let mut one = |input: &[u32], cut: u32| {
        let (want, after) = expect(input, cut as usize);
        let mut buf = vec![0xa5a5a5a5; input.len() + 2];
        buf[1..=input.len()].copy_from_slice(input);
        let got = call(&mut buf[1..=input.len()], cut);
        assert_eq!(want, got, "case {trials}, cut {cut}");
        assert_eq!(after, &buf[1..=input.len()], "case {trials}, cut {cut}");
        assert_eq!(buf[0], 0xa5a5a5a5);
        assert_eq!(buf[input.len() + 1], 0xa5a5a5a5);
        trials += 1;
    };
    // Reproduce the public Astra packet family at 20cf1121.
    for n in 0..=6 {
        for mut code in 0..5usize.pow(n) {
            let mut input = vec![0; n as usize];
            for x in &mut input {
                *x = alphabet[code % 5];
                code /= 5;
            }
            for cut in 0..=n + 1 {
                one(&input, cut);
            }
        }
    }
    // Consecutive calls with unequal returns, same keys in both halves,
    // a wrapping counter and a late invalid key after a valid prefix.
    for n in [15, 16, 17, 31, 32, 33, 255, 256, 257] {
        let mut a = vec![0; n];
        a.extend([u32::MAX, 19]);
        one(&a, n as u32);
        a[n - 1] = 2;
        one(&a, n as u32);
        a[0] = 3;
        one(&a, n as u32);
        one(&a, u32::MAX);
    }
    trials
}

#[test]
fn compare_independent_counting_orders() {
    let cases = check(|input, cut| {
        let Some((keys, bins)) = input.split_at_mut_checked(cut as usize) else {
            return 1 << 32;
        };
        for (i, &k) in keys.iter().enumerate() {
            if k as usize >= bins.len() {
                return (2 << 32) | i as u64;
            }
        }
        for &k in keys.iter() {
            let bin = &mut bins[k as usize];
            *bin = bin.wrapping_add(1);
        }
        0
    });
    assert_eq!(cases, 151_367 + 36);
}

#[test]
#[should_panic(expected = "case")]
fn premature_write_on_late_error() {
    check(|input, cut| {
        let (status, answer) = expect(input, cut as usize);
        input.copy_from_slice(&answer);
        if status == ((2 << 32) | 1) && input.len() > cut as usize {
            input[cut as usize] ^= 1;
        }
        status
    });
}
