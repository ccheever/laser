//! @ref LLP 0046.018#decision-test — independent results, including full unsigned maxima.
#[allow(dead_code, unused_imports)]
mod windows;
use windows::ffi::LaserSlice;
type Op = unsafe extern "C" fn(LaserSlice<u8>, *mut u64) -> u32;
type Case = (usize, Op, fn(&[u8]) -> u64);
const CASES: &[Case] = &[/* CASES */];

fn order(bytes: &[u8]) -> u64 {
    bytes
        .chunks_exact(16)
        .fold(0, |acc, s| (acc << 8) | u64::from(s[15]))
}
fn combine(bytes: &[u8]) -> u64 {
    u64::from(bytes[15] | bytes.last().unwrap())
}
fn maximum(bytes: &[u8]) -> u64 {
    u64::from(*bytes.iter().max().unwrap())
}
fn call(op: Op, bytes: &[u8], status: u32, want: u64) {
    let mut out = u64::MAX;
    let data = LaserSlice {
        ptr: bytes.as_ptr(),
        len: bytes.len() as u32,
    };
    assert_eq!(unsafe { op(data, &mut out) }, status);
    assert_eq!(out, want);
}
fn main() {
    let data = std::array::from_fn::<_, 80, _>(|i| (i * 29 + 3) as u8);
    for &(len, op, expected) in CASES {
        for at in 0..16 {
            let bytes = &data[at..at + len];
            for i in 0..len {
                call(op, &bytes[..i], 1, u64::MAX);
            }
            call(op, bytes, 0, expected(bytes));
        }
    }
    for i in 0..16 {
        for b in 0..=255 {
            let mut bytes = [0; 16];
            bytes[i] = b;
            call(windows::ffi::laser_max00, &bytes, 0, u64::from(b));
            bytes[(i + 1) % 16] = 127;
            bytes[(i + 2) % 16] = 128;
            call(windows::ffi::laser_max73, &bytes, 0, maximum(&bytes));
        }
    }
    let bad = windows::ffi::laser_wrong;
    if std::env::args().any(|s| s == "--check-asm") {
        call(bad, &data[..32], 4, u64::MAX);
    } else {
        assert_ne!(data[30], data[31]);
        call(bad, &data[..32], 0, u64::from(data[30]));
    }
    println!(
        "{} positive windows and one negative control passed",
        CASES.len()
    );
}
