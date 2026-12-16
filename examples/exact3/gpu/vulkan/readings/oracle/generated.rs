// Exercise the release ABI of the joined unit. The generator draws opaque
// Unix bytes, exact tags and near misses from a reproducible stream.
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

mod k {
    include!("joined/abi/readings.rs");
}
include!("reference.in");

fn next(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}

fn stale_restarts() {
    for (size, step) in [
        (18, k::gv_readings_cache as fn(&mut [u64]) -> _),
        (20, k::gv_reading_step),
        (183, k::gv_readings_frames),
        (20, k::gv_readings_attempt),
    ] {
        let mut q = vec![0u64; size];
        for ticket in [1, u64::MAX] {
            q[1] = ticket;
            let before = q.clone();
            assert_eq!(step(&mut q), Ok(4), "restart size={size} ticket={ticket}");
            assert_eq!(q, before);
            assert_eq!(step(&mut q[..size - 1]), Ok(3));
            assert_eq!(q, before);
        }
    }
}

fn main() {
    stale_restarts();
    let seed = 0xf8e6_5055_2f76_6b31u64;
    let mut state = seed;
    let mut bytes = Vec::new();
    let mut out = Vec::new();
    let mut counts = [0usize; 3];
    for i in 0..1_000_000usize {
        bytes.clear();
        let tag = TAGS[i % TAGS.len()].as_bytes();
        let x = next(&mut state) as usize;
        match i % 12 {
            0 => bytes.extend_from_slice(tag),
            1 => bytes.extend_from_slice(&tag[..x % tag.len()]),
            2 => {
                bytes.extend_from_slice(tag);
                bytes.push(x as u8);
            }
            3 => {
                bytes.extend_from_slice(tag);
                bytes[x % tag.len()] = (i / 12) as u8;
            }
            4 => bytes.extend_from_slice(b"/a//.././b/"),
            5 => bytes.extend_from_slice(b"\0\r\n\t\x7f\xff"),
            6 => bytes.extend_from_slice("ø/é文🦀".as_bytes()),
            7 => bytes.push((i / 12) as u8),
            8 if x & 255 == 0 => bytes.resize(4096, b'z'),
            _ => {
                for _ in 0..(x % 96) {
                    bytes.push(next(&mut state) as u8);
                }
                if x & 128 != 0 {
                    bytes.push(b'/');
                }
            }
        }
        let valid = std::str::from_utf8(&bytes).ok();
        let expected = TAGS
            .iter()
            .position(|t| Some(*t) == valid)
            .unwrap_or(TAGS.len())
            + 1;
        let actual = k::gv_readings_filter(&bytes);
        assert_eq!(
            actual,
            Ok(u32::try_from(expected).unwrap()),
            "filter {i} {bytes:?}"
        );
        counts[0] += 1;

        let leaf = (x >> 9) & 1;
        let op = [3618, 3645][leaf];
        let present = x % 17 != 0;
        let path = Path::new(OsStr::from_bytes(&bytes)).join(LEAVES[leaf]);
        let reference = if present {
            path.as_os_str().as_bytes()
        } else {
            MISSING.as_bytes()
        };
        let short = x % 5 == 0;
        let cap = reference.len() - usize::from(short);
        out.resize(cap, 0);
        out.fill(0xaa);
        let n = k::gv_readings_quad(present, &bytes, op, &mut out);
        let want = if short {
            u32::MAX
        } else if !present {
            u32::MAX - 1
        } else {
            u32::try_from(cap).unwrap()
        };
        assert_eq!(
            n,
            Ok(want),
            "quad {i} {op} {bytes:?} present={present} cap={cap}"
        );
        if short {
            assert!(out.iter().all(|b| *b == 0xaa), "quad {i} {op} {bytes:?}");
        } else {
            assert_eq!(out, reference, "quad {i} {op} {bytes:?}");
        }
        counts[1] += 1;

        let reason = (x % 7) as u32;
        let name = String::from_utf8_lossy(&bytes);
        let error = ["", "EIO", "é\n\0\t", "not found (os error 2)"][x >> 11 & 3];
        let expected = message(reason, &name, error);
        let cap = expected.len() - usize::from(x % 3 == 0);
        out.resize(cap, 0);
        out.fill(0xaa);
        let n = k::gv_readings_message(reason, name.as_bytes(), error.as_bytes(), &mut out);
        let want = if cap < expected.len() {
            u32::MAX
        } else {
            u32::try_from(cap).unwrap()
        };
        assert_eq!(
            n,
            Ok(want),
            "message {i} {reason} {name:?} {error:?} cap={cap}"
        );
        if want != u32::MAX {
            assert_eq!(
                out,
                expected.as_bytes(),
                "message {i} {reason} {name:?} {error:?}"
            );
        }
        counts[2] += 1;
    }
    println!(
        r#"{{"seed":"{seed:x}","filter":{},"quad":{},"message":{}}}"#,
        counts[0], counts[1], counts[2]
    );
}
