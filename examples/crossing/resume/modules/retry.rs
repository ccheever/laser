//! @ref LLP 0049.017.010.001#what-survives-a-retry
use super::*;

fn reference(a: &[u8], b: &[u8], c: &[u8], pcs: &mut [u32]) -> u64 {
    if oracle(a, pcs).status != 0 {
        return ABSENT + 1;
    }
    let r = oracle(b, pcs);
    if r.status != 0 {
        return ABSENT + 2;
    }
    if r.count == 0 {
        return ABSENT + 3;
    }
    let saved = observe_count(r, pcs);
    if oracle(c, pcs).status != 0 {
        saved
    } else {
        ABSENT + 4
    }
}

unsafe extern "C" {
    fn trial_byte(src: k::LaserSlice<u8>, dst: k::LaserMutSlice<u32>, out: *mut u64) -> u32;
    fn trial_limited(src: k::LaserSlice<u8>, dst: k::LaserMutSlice<u32>, out: *mut u64) -> u32;
}

fn abi<const LIMIT: bool>(src: &[u8], dst: &mut [u32]) -> u64 {
    let a = k::LaserSlice {
        ptr: src.as_ptr(),
        len: u32::try_from(src.len()).unwrap(),
    };
    let b = k::LaserMutSlice {
        ptr: dst.as_mut_ptr(),
        len: u32::try_from(dst.len()).unwrap(),
    };
    let mut out = 0;
    // SAFETY: all borrows remain live. Distinct mutable references are exclusive.
    let status = unsafe {
        if LIMIT {
            trial_limited(a, b, &mut out)
        } else {
            trial_byte(a, b, &mut out)
        }
    };
    k::LaserError::from_status(status).unwrap();
    out
}

fn bounded(src: &[u8], dst: &mut [u32]) -> u64 {
    k::bounded_last(src, dst).unwrap()
}

fn advancing(src: &[u8], dst: &mut [u32]) -> u64 {
    k::advancing_last(src, dst).unwrap()
}

pub fn check(code: &[u8], cap: usize) {
    let mut want: Vec<u32> = (0..cap + 2).map(|x| 0x99aa0000 ^ x as u32).collect();
    let old = want.clone();
    let result = oracle(code, &mut want[1..=cap]);
    let value = observe_count(result, &want[1..=cap]);
    fn from_k(src: &[u8], dst: &mut [u32]) -> u64 {
        k::direct_last(src, dst).unwrap()
    }
    fn byte_k(src: &[u8], dst: &mut [u32]) -> u64 {
        k::byte_last(src, dst).unwrap()
    }
    for f in [
        direct::<true>,
        direct::<false>,
        from_k,
        byte_k,
        abi::<false>,
        bounded,
        limited,
        abi::<true>,
        advancing,
    ] {
        let mut actual = old.clone();
        assert_eq!(f(code, &mut actual[1..=cap]), value);
        assert_eq!(actual, want);
    }
    for (a, b, c) in [
        (&[1][..], code, &[1, 1, 255][..]),
        (code, &[0x70, 0, 1], &[1, 1, 0x70]),
        (&[1], &[0x70, 0, 1], code),
    ] {
        let (mut expected, mut actual) = (old.clone(), old.clone());
        let r = reference(a, b, c, &mut expected[1..=cap]);
        assert_eq!(observe::retry(a, b, c, &mut actual[1..=cap]).unwrap(), r);
        assert_eq!(expected, actual);
    }
}

pub fn cases() {
    // A retry may write the same bits. Independently start the decoder
    // with different contents and check all five fields and both PCs.
    super::check(&[0x70, 0, 1, 255], 2);
    for init in [0, 99, u32::MAX] {
        for (c, status, second, written) in [
            (&[1, 1, 255][..], 2, 1, 2),
            (&[1, 1, 0x70], 3, 1, 2),
            (&[1, 1, 1], 4, 1, 2),
            (&[0x70, 0, 255], 2, 2, 1),
            (&[0x70, 0, 1, 255], 2, 2, 2),
        ] {
            let mut cells = [init; 4];
            let got = observe::retry(&[1], &[0x70, 0, 1], c, &mut cells[1..3]).unwrap();
            assert_eq!(got, 2);
            assert_eq!(cells, [init, 0, second, init]);
            let b = oracle(c, &mut cells[1..3]);
            assert_eq!((b.status, b.written, b.count), (status, written, 0));
        }
    }
}

pub fn measure(name: &str, reps: usize, batches: &mut [(&[u8], Vec<u32>)]) {
    samples::paired(
        name,
        reps,
        [
            "guard",
            "direct",
            "guard2",
            "flat",
            "tuned",
            "word",
            "byte",
            "table",
            "abi",
            "bounded",
            "limited",
            "limit_abi",
            "advancing",
        ],
        |j| {
            for (code, buf) in batches.iter_mut() {
                let code = black_box(*code);
                let p = black_box(buf.as_mut_slice());
                black_box(match j {
                    0 | 2 => observe::last_pc(code, p).unwrap(),
                    1 => k::direct_last(code, p).unwrap(),
                    3 => observe_count(flat::boundaries::<true>(code, p), p),
                    4 => observe_count(tuned(code, p), p),
                    5 => direct::<false>(code, p),
                    6 => direct::<true>(code, p),
                    7 => k::byte_last(code, p).unwrap(),
                    8 => abi::<false>(code, p),
                    9 => bounded(code, p),
                    10 => limited(code, p),
                    11 => abi::<true>(code, p),
                    _ => advancing(code, p),
                });
                black_box(p);
            }
        },
    );
}
