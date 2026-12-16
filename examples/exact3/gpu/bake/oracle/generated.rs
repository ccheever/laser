use crate::ffi;
use exact_gpu_device::*;
include!(concat!(env!("S"), "/more_original.rs"));

pub fn run(count: usize) {
    crate::variants::scale(count);
    let mut seed = 8193u32;
    for i in 0..count {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed >> 8
        };
        let mut raw = Vec::new();
        for _ in 0..next() % 6 {
            raw.extend(next().to_le_bytes());
        }
        if i % 7 == 0 {
            raw.extend(b"/* a\n /* b */ \0 */");
        }
        if i % 3 == 0 {
            raw.push(i as u8);
        }
        let s = String::from_utf8_lossy(&raw);
        let mut dst = [0; 384];
        let n = ffi::gb_effect(s.as_bytes(), &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], effect(&s).as_bytes(), "{s:?}");
        let name = (i % 3 != 1).then_some(&s[..]);
        let n = ffi::gb_override(1, name.is_some(), s.as_bytes(), &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], denied(name).as_bytes(), "{s:?}");
        let mut ranges = Vec::new();
        for _ in 0..next() % 7 {
            let start = next() % (raw.len() as u32 + 1);
            let len = next() % (raw.len() as u32 + 1 - start);
            ranges.extend([start, len]);
        }
        if i % 7 == 1 {
            ranges.extend([u32::MAX, 1]);
        }
        if i % 7 == 2 {
            ranges.extend([0, u32::MAX]);
        }
        let commands = ranges
            .chunks_exact(2)
            .map(|w| Command::WriteBuffer {
                buffer: Handle::new(0, 1),
                offset: 0,
                bytes: ByteRange {
                    offset: w[0],
                    length: w[1],
                },
            })
            .collect();
        let source = Frame {
            commands,
            bytes: raw,
        };
        let mut frame = source.clone();
        let answer = compact_arena(&source, &mut frame);
        let input = ranges.clone();
        let code = ffi::gb_compact(&source.bytes, &mut ranges, &mut dst).unwrap();
        if let Err(e) = answer {
            assert_eq!(
                e,
                "byte range outside arena; fix: append bytes before naming them"
            );
            assert_eq!(code, 1u64 << 32, "{input:?} {:?}", source.bytes);
        } else {
            assert_eq!(
                code,
                frame.bytes.len() as u64,
                "{input:?} {:?}",
                source.bytes
            );
            assert_eq!(
                &dst[..code as usize],
                frame.bytes,
                "{input:?} {:?}",
                source.bytes
            );
            for (pair, c) in ranges.chunks_exact(2).zip(frame.commands) {
                let Command::WriteBuffer { bytes, .. } = c else {
                    unreachable!()
                };
                assert_eq!(
                    pair,
                    [bytes.offset, bytes.length],
                    "{input:?} {:?}",
                    source.bytes
                );
            }
        }
    }
    println!("effect_probe {count}\noverride_names {count}\nrecording_ranges {count}");
}
