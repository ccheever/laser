//! @ref LLP 0046.018#revision — keep the default engine and both Rust controls.
#![allow(dead_code, unused_imports)]
use std::hint::black_box;
mod bad;
mod checked;
mod direct;
mod narrow;
mod pairs;
mod portable;
mod replay;
mod scalar;
#[cfg(choices)]
mod small;
#[cfg(choices)]
mod wide;

#[inline]
fn chunks(bytes: &[u8]) -> bool {
    let mut groups = bytes.chunks_exact(64);
    for group in &mut groups {
        if group.iter().fold(0, |acc, &b| acc | b) >= 128 {
            return false;
        }
    }
    groups.remainder().is_ascii()
}

#[inline]
fn neon(bytes: &[u8]) -> bool {
    use std::arch::aarch64::*;
    let mut groups = bytes.chunks_exact(64);
    for group in &mut groups {
        // Arm64 baseline. Each unaligned load stays inside this exact chunk.
        let p = group.as_ptr();
        let peak = unsafe {
            let lo = vorrq_u8(vld1q_u8(p), vld1q_u8(p.add(16)));
            let hi = vorrq_u8(vld1q_u8(p.add(32)), vld1q_u8(p.add(48)));
            vmaxvq_u8(vorrq_u8(lo, hi))
        };
        if peak >= 128 {
            return false;
        }
    }
    groups.remainder().is_ascii()
}

fn check(s: &[u8]) {
    let want = s.iter().all(|&b| b < 128);
    assert_eq!(s.is_ascii(), want);
    assert_eq!(chunks(s), want);
    assert_eq!(neon(s), want);
    assert_eq!(ibex_vm::simd::is_ascii_simd(s), want);
    #[cfg(hybrid)]
    assert_eq!(ibex_vm::laser_vm_simd::is_ascii_simd(s).unwrap(), want);
    assert_eq!(portable::scan(s).unwrap(), want);
    assert_eq!(checked::scan(s).unwrap(), want);
    assert_eq!(scalar::scan(s).unwrap(), want);
    assert_eq!(narrow::scan(s).unwrap(), want);
    assert_eq!(direct::scan(s).unwrap(), want);
    #[cfg(choices)]
    {
        assert_eq!(small::scan(s).unwrap(), want);
        assert_eq!(wide::scan(s).unwrap(), want);
    }
    assert_eq!(replay::scan(s).unwrap(), want);
}

fn exercise() {
    let mut bytes = [b'a'; 272];
    for at in 0..16 {
        for len in 0..=256 {
            let s = &mut bytes[at..at + len];
            check(s);
            if len != 0 {
                for pos in [0, len / 2, len - 1] {
                    s[pos] = 0x80;
                    check(s);
                    s[pos] = b'a';
                }
            }
        }
    }
    for pos in 0..128 {
        for b in 0..=255 {
            bytes[pos] = b;
            check(&bytes[..129]);
        }
        bytes[pos] = b'a';
    }
    for at in [63, 127] {
        bytes[at] = 0x80;
        let view = bad::LaserSlice {
            ptr: bytes.as_ptr(),
            len: (at + 1) as u32,
        };
        for mut answer in [false, true] {
            let before = answer;
            assert_eq!(unsafe { bad::bad_scan(view, &mut answer) }, 4);
            assert_eq!(answer, before);
        }
        bytes[at] = b'a';
    }
    println!("scanner boundaries, lane values and differential errors passed");
}

fn run(action: &str, name: &str, inputs: &[&[u8]]) {
    if action == "check" {
        let mut bands = [0; 4];
        for s in inputs {
            check(s);
            bands[match s.len() {
                0..16 => 0,
                16..32 => 1,
                32..64 => 2,
                _ => 3,
            }] += 1;
        }
        let bytes = inputs.iter().map(|s| s.len()).sum::<usize>();
        println!("input {name} {bands:?} {bytes} bytes");
        return;
    }
    macro_rules! batch {
        ($s:ident, $body:expr) => {
            || {
                for &$s in black_box(inputs) {
                    black_box($body);
                }
            }
        };
    }
    macro_rules! compare {
        ($m:ident) => {
            pairs::pair(
                action,
                name,
                stringify!($m),
                batch!(s, ibex_vm::simd::is_ascii_simd(s)),
                batch!(s, $m::scan(s).unwrap()),
            );
        };
    }
    compare!(portable);
    compare!(checked);
    compare!(scalar);
    compare!(narrow);
    compare!(direct);
    compare!(replay);
    #[cfg(choices)]
    {
        compare!(small);
        compare!(wide);
        macro_rules! versus {
            ($left:ident,$right:ident) => {
                pairs::pair(
                    action,
                    name,
                    concat!(stringify!($left), "-", stringify!($right)),
                    batch!(s, $left::scan(s).unwrap()),
                    batch!(s, $right::scan(s).unwrap()),
                )
            };
        }
        versus!(scalar, small);
        versus!(scalar, wide);
        versus!(scalar, direct);
        versus!(small, direct);
        versus!(wide, direct);
    }
    pairs::pair(
        action,
        name,
        "std",
        batch!(s, s.is_ascii()),
        batch!(s, direct::scan(s).unwrap()),
    );
    pairs::pair(
        action,
        name,
        "chunks",
        batch!(s, chunks(s)),
        batch!(s, direct::scan(s).unwrap()),
    );
    pairs::pair(
        action,
        name,
        "neon",
        batch!(s, neon(s)),
        batch!(s, direct::scan(s).unwrap()),
    );
    #[cfg(hybrid)]
    pairs::pair(
        action,
        name,
        "kernel",
        batch!(s, ibex_vm::laser_vm_simd::is_ascii_simd(s).unwrap()),
        batch!(s, direct::scan(s).unwrap()),
    );
    if action != "memory" {
        pairs::pair(
            action,
            name,
            "portable-vs-direct",
            batch!(s, portable::scan(s).unwrap()),
            batch!(s, direct::scan(s).unwrap()),
        );
        pairs::pair(
            action,
            name,
            "narrow-vs-direct",
            batch!(s, narrow::scan(s).unwrap()),
            batch!(s, direct::scan(s).unwrap()),
        );
    }
}

fn main() {
    let action = std::env::args().nth(1).unwrap();
    if action == "check" {
        exercise();
    }
    for file in std::env::args().skip(2) {
        let data = std::fs::read(&file).unwrap();
        let m = ibex_bc::verify_module_header(&data).unwrap();
        let strings: Vec<_> = (0..m.header.num_strings)
            .map(|i| m.string_entry(i).unwrap())
            .filter(|e| !e.is_two_byte)
            .map(|e| e.raw)
            .collect();
        run(
            &action,
            std::path::Path::new(&file)
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap(),
            &strings,
        );
    }
    let mut long = [b'x'; 16384];
    run(&action, "ascii", &[&long]);
    long[16383] = 0x80;
    run(&action, "late", &[&long]);
    long[0] = 0x80;
    // One early exit can take less than one integer nanosecond on
    // average. Time a batch so rounding cannot erase the measurement.
    run(&action, "early256", &[&long[..]; 256]);
    let band = [b'x'; 128];
    let medium: Vec<_> = (16..=127).map(|n| &band[..n]).collect();
    run(&action, "medium", &medium);
}
