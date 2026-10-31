//! [inferred] Native word tests for exact footprints and the fixed leaf interface.
use crate::{Arm, Engine, json_string_scan, padded};

fn rng(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
    *state
}

fn aligned(input: &[u8], seed: u64, alignment: usize) -> (Vec<u8>, usize) {
    let mut buf = padded(input, seed, 64);
    let offset = (alignment + 64 - buf.as_ptr() as usize % 64) % 64;
    buf.copy_within(64..64 + input.len() + 64, offset);
    assert_eq!((buf.as_ptr() as usize + offset) % 64, alignment);
    (buf, offset)
}

fn scan_case(input: &[u8], pos: usize, limit: usize, alignment: usize, seed: u64) {
    let (buf, alignment) = aligned(input, seed, alignment);
    let before = buf.clone();
    let expected = (pos..limit)
        .find(|&i| input[i] < 32 || matches!(input[i], b'"' | b'\\'))
        .unwrap_or(limit);
    let mut dst = vec![0xa5; limit - pos + 64 + 16];
    let after =
        unsafe { json_string_scan(buf[alignment..].as_ptr(), pos, limit, dst.as_mut_ptr()) };
    assert_eq!(after, expected, "pos={pos} limit={limit} align={alignment}");
    assert_eq!(&dst[..after - pos], &input[pos..after]);
    // The whole stopping vector is allowed; nothing beyond it is.
    let written = if pos == limit {
        0
    } else {
        ((after - pos) / 16 + 1) * 16
    };
    let written = written.min((limit - pos).div_ceil(16) * 16);
    assert!(dst[written..].iter().all(|&b| b == 0xa5));
    assert_eq!(buf, before);
}

#[test]
fn strings_offsets_alignments_and_long_runs() {
    let mut calls = 0;
    for alignment in 0..64 {
        for offset in 0..64 {
            for special in (0..32).chain([b'"', b'\\']) {
                let mut input = vec![b'a'; 96];
                input[7 + offset] = special;
                for seed in [0, u64::MAX, 0x778899] {
                    scan_case(&input, 7, 80, alignment, seed);
                    calls += 1;
                }
            }
        }
        for len in [0, 1, 15, 16, 17, 63, 64, 65, 4096, 65536] {
            let mut input = vec![b'x'; len + 1];
            input[len] = b'"';
            scan_case(&input, 0, len + 1, alignment, u64::MAX);
            scan_case(&input, 0, len, alignment, 0);
            calls += 2;
        }
    }
    let mut state = 0x7da11;
    for i in 0..20000 {
        let len = (rng(&mut state) % 1024) as usize;
        let mut input = vec![0; len];
        for b in &mut input {
            *b = (rng(&mut state) >> 32) as u8;
        }
        let pos = (rng(&mut state) as usize) % (len + 1);
        let limit = pos + (rng(&mut state) as usize) % (len - pos + 1);
        scan_case(&input, pos, limit, i % 64, rng(&mut state));
        calls += 1;
    }
    eprintln!("string leaf: {calls} cases passed");
}

fn index_case(input: &[u8], alignment: usize, seed: u64) {
    let (buf, alignment) = aligned(input, seed, alignment);
    let src = &buf[alignment..];
    let mut reference = Engine::new(Arm::Rust, 2, input.len());
    let valid = reference.run(src, input.len(), 0);
    let expected = if valid {
        reference.projection()
    } else {
        vec![]
    };
    for arm in [Arm::Words, Arm::WordsSeparate] {
        let mut engine = Engine::new(arm, 2, input.len());
        engine.w.indexes.fill(0xdeadbeef);
        assert_eq!(
            engine.run(src, input.len(), 0),
            valid,
            "{arm:?} length={} input={:?}",
            input.len(),
            &input[..input.len().min(80)]
        );
        if valid {
            assert_eq!(engine.projection(), expected, "{arm:?}, input={input:?}");
            assert_eq!(engine.w.indexes[engine.w.nindex], input.len() as u32);
            assert!(
                engine.w.indexes[engine.w.nindex + 1..]
                    .iter()
                    .all(|&i| i == 0xdeadbeef)
            );
        }
        assert!(
            engine.w.indexes[input.len() + 1..]
                .iter()
                .all(|&i| i == 0xdeadbeef)
        );
    }
}

#[test]
fn stage1_boundaries_masks_and_carries() {
    let mut calls = 0;
    for alignment in 0..64 {
        for offset in 0..192 {
            for run in 0..8 {
                let mut input = vec![b' '; offset];
                input.push(b'"');
                input.extend(std::iter::repeat_n(b'\\', run));
                input.extend(b"\"x\" : true,[]{}\n");
                input.extend(std::iter::repeat_n(b' ', 192 - offset));
                for seed in [0, u64::MAX, 0x778899] {
                    index_case(&input, alignment, seed);
                    calls += 1;
                }
            }
        }
    }
    // All possible single bytes at every block position also test arbitrary
    // malformed tier-(ii) input, including escapes outside string context.
    for byte in 0..=255u8 {
        for offset in 0..128 {
            let mut input = vec![b' '; 130];
            input[offset] = byte;
            index_case(&input, offset % 64, 0x1234);
            calls += 1;
        }
    }
    eprintln!("stage 1: {calls} boundary cases passed");
}

#[test]
fn stage1_small_byte_mutations() {
    for fixture in [
        b"{\"a\":[1,true,null,\"x\\u1234\"]}".as_slice(),
        b"[\"\\ud83d\\ude03\",-1.25e-9]",
    ] {
        for pos in 0..fixture.len() {
            for byte in 0..=255 {
                let mut input = fixture.to_vec();
                input[pos] = byte;
                index_case(&input, pos % 64, 0);
            }
        }
    }
}

#[test]
fn stage1_random_lexical_streams() {
    let mut state = 0x137af26;
    let alphabet = b"  \r\n\t\"\\\\\\[]{}:,an012\x0c\x1a";
    for i in 0..30000 {
        let len = (rng(&mut state) % 1024) as usize;
        let mut input = vec![0; len];
        for b in &mut input {
            *b = alphabet[(rng(&mut state) >> 32) as usize % alphabet.len()];
        }
        index_case(&input, i % 64, rng(&mut state));
    }
}
