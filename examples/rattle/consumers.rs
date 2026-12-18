// @ref LLP 0050.001.000#two-fixtures-and-a-transfer
use super::{bounded, cut, exact, full, guard, omit, original, portable, skip, store, swap};

type Scan = fn(&[u64], &[u64], &mut [u64], &mut [u64]) -> u64;

fn forward(d: &[u64], u: &[u64], seed: [u64; 4], j: usize) -> u64 {
    let mut value = 0;
    for b in 0..64 {
        let bit = 1u64 << b;
        let first = (j..d.len()).step_by(4).find(|&i| (u[i] | d[i]) & bit != 0);
        value |= first.map_or(seed[j % 4], |i| u[i]) & bit;
    }
    value
}

fn mismatch(call: Scan, d: &[u64], u: &[u64], m: usize, n: usize) -> bool {
    let mut x = [0xa5; 10];
    let mut y = [0x5a; 10];
    let (mut a, mut b) = (x, y);
    let valid = [u.len(), m, n] == [d.len(); 3] && m % 4 == 0;
    if valid {
        for j in 0..m {
            a[j + 1] = forward(d, u, [0; 4], j);
            b[j + 1] = forward(d, u, [0; 4], j + 4) & !d[j];
        }
    }
    let reply = call(d, u, &mut x[1..1 + m], &mut y[1..1 + n]);
    (x, y, reply) != (a, b, valid as u64)
}

pub fn scans() {
    macro_rules! check {
        ($arm:ident, $shapes:expr, $bits:expr) => {{
            let call: Scan = |d, u, x, y| $arm::run(d, u, x, y).unwrap();
            let mut shapes = 0;
            let mut bits = 0;
            let d = [1, 2, 4, 8, 0, 0, 0, 0];
            let u = [16, 32, 64, 128, 3, 6, 12, 9];
            for i in 0..=8 {
                for j in 0..=8 {
                    if stringify!($arm) == "omit" && j < i {
                        continue;
                    }
                    for m in 0..=8 {
                        for n in 0..=8 {
                            shapes += mismatch(call, &d[..i], &u[..j], m, n) as usize;
                        }
                    }
                }
            }
            for n in [4, 8] {
                for lane in 0..4 {
                    for b in 0..64 {
                        for mask in 0u64..(1 << (n / 2)) {
                            let mut defs = [0; 8];
                            let mut uses = [0; 8];
                            for j in (lane..n).step_by(4) {
                                let k = (j - lane) / 2;
                                defs[j] = (mask >> k & 1) << b;
                                uses[j] = (mask >> (k + 1) & 1) << b;
                            }
                            bits += mismatch(call, &defs[..n], &uses[..n], n, n) as usize;
                        }
                    }
                }
            }
            println!("{} shape {shapes} bits {bits}", stringify!($arm));
            assert_eq!((shapes, bits), ($shapes, $bits));
            if ($shapes, $bits) == (0, 0) {
                assert!(!mismatch(call, &u, &u, 8, 8));
            }
        }};
    }
    check!(exact, 0, 0);
    check!(guard, 0, 0);
    check!(portable, 0, 0);
    check!(skip, 0, 0);
    check!(swap, 2, 3584);
    check!(omit, 12, 0);
    check!(store, 2, 896);
    segments();
}

// @ref LLP 0050.001.003#a-small-theorem-to-attempt
fn segments() {
    let d: Vec<_> = (0..66u64)
        .map(|i| i.wrapping_mul(0xdeadbeef98765431))
        .collect();
    let u: Vec<_> = d.iter().map(|x| x.rotate_left(27)).collect();
    let seed = [1, u64::MAX, 1 << 63, 17];
    let mut witnesses = 0;
    for n in (0..=64).step_by(4) {
        for mid in (0..=n).step_by(4) {
            let mut x = [0xa5; 66];
            let mut y = [0x5a; 66];
            let (mut want_x, mut want_y) = (x, y);
            let d = &d[1..1 + n];
            let u = &u[1..1 + n];
            for j in 0..n {
                want_x[1 + j] = forward(d, u, seed, j);
                want_y[1 + j] = forward(d, u, seed, j + 4) & !d[j];
            }
            let mut carry = seed;
            for (lo, hi) in [(mid, n), (0, mid)] {
                let range = 1 + lo..1 + hi;
                assert_eq!(
                    cut::segment(
                        &carry,
                        &d[lo..hi],
                        &u[lo..hi],
                        &mut x[range.clone()],
                        &mut y[range]
                    )
                    .unwrap(),
                    1
                );
                if lo != hi {
                    carry.copy_from_slice(&x[1 + lo..5 + lo]);
                }
                for lane in 0..4 {
                    assert_eq!(carry[lane], forward(d, u, seed, lo + lane));
                }
                if lo == mid && mid != 0 && mid != n && carry != seed {
                    witnesses += 1;
                }
            }
            assert_eq!((x, y), (want_x, want_y));
        }
    }
    assert!(witnesses > 0);
    println!("153 cuts, {witnesses} distinguish a stale seed at the boundary");
}

#[derive(Debug, PartialEq)]
struct Reply(u32, u32, u32, u8, u8);

// Scan in wide offsets before applying the caller's output limit. Lengths
// come from Ibex3 OpcodeSpec, independent of the generated K module.
fn reference(code: &[u8], capacity: usize) -> (Reply, Vec<u32>) {
    let mut valid = vec![];
    let mut pc = 0;
    let mut status = 0;
    while pc < code.len() {
        let size = (include_bytes!("layout.bin")[2 * code[pc] as usize] & 15) as usize;
        if size == 0 {
            status = 2;
            break;
        }
        if pc + size > code.len() {
            status = 3;
            break;
        }
        valid.push(pc as u32);
        pc += size;
    }
    if valid.len() > capacity {
        pc = valid[capacity] as usize;
        status = 4;
        valid.truncate(capacity);
    }
    let k = valid.len() as u32;
    let published = if status == 0 { k } else { 0 };
    (
        Reply(
            pc as u32,
            published,
            k,
            status,
            code.get(pc).copied().unwrap_or(0),
        ),
        valid,
    )
}

pub fn decoder(code: &[u8], cap: usize) {
    let (expected, valid) = reference(code, cap);
    macro_rules! exercise {
        ($module:ident) => {{
            let mut reused = vec![0xa55aa55a; cap + 2];
            for (bytes, fresh) in [(&vec![1; cap][..], false), (code, false), (code, true)] {
                let mut new;
                let storage = if fresh {
                    new = vec![0; cap + 2];
                    &mut new
                } else {
                    &mut reused
                };
                let mut want = storage.clone();
                let other;
                let (result, starts) = if bytes == code {
                    (&expected, &valid)
                } else {
                    other = reference(bytes, cap);
                    (&other.0, &other.1)
                };
                want[1..1 + starts.len()].copy_from_slice(starts);
                let r = $module::decode_pcs(bytes, &mut storage[1..1 + cap]).unwrap();
                let got = Reply(r.pc, r.count, r.written, r.status, r.wire);
                assert_eq!(&got, result, "{} {cap} {bytes:?}", stringify!($module));
                assert_eq!(*storage, want);
                let published = &storage[1..1 + r.count as usize];
                assert_eq!(published, if r.status == 0 { &starts[..] } else { &[] });
            }
        }};
    }
    exercise!(original);
    exercise!(bounded);
    exercise!(full);
}

pub fn wires() {
    for n in 0..=5 {
        for mut id in 0..3u32.pow(n) {
            let bytes: Vec<_> = (0..n)
                .map(|_| {
                    let byte = [1, 0x74, 255][(id % 3) as usize];
                    id /= 3;
                    byte
                })
                .collect();
            for cap in 0..=5 {
                decoder(&bytes, cap);
            }
        }
    }
    for op in 0..=255 {
        let mut bytes = [0; 9];
        bytes[0] = 1;
        bytes[1] = op;
        for len in 2..=9 {
            for cap in [0, 1, 2, 9] {
                decoder(&bytes[..len], cap);
            }
        }
    }
    println!("decoder 2184 + 8192 cases, fresh and reused");
}
