mod decoded;
use crate::ah_answers as answer;
use crate::{
    transforms::TRANSFORM_TAIL_MAGIC, vectors::VECTOR_TAIL_MAGIC, video::VIDEO_TAIL_MAGIC,
};
use std::hint::black_box;
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
fn next(x: &mut u32) -> u32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x
}
fn put(b: &mut Vec<u8>, n: u32) {
    b.extend(n.to_le_bytes());
}
fn frame(tag: usize, i: u32, seed: &mut u32) -> Vec<u8> {
    let mut b = Vec::new();
    put(
        &mut b,
        [VIDEO_TAIL_MAGIC, VECTOR_TAIL_MAGIC, TRANSFORM_TAIL_MAGIC][tag],
    );
    let flags = if tag == 2 && i % 5 != 0 {
        (i % 4) as u8
    } else {
        (i / 3) as u8
    };
    b.push(flags);
    let nr = next(seed) % 5;
    put(&mut b, nr);
    for _ in 0..nr {
        put(&mut b, next(seed));
    }
    let count = next(seed) % 4;
    put(&mut b, count);
    for j in 0..count {
        put(&mut b, next(seed));
        if tag == 2 {
            for _ in 0..5 + ((flags >> 1) & 1) {
                put(&mut b, next(seed));
            }
        } else {
            put(&mut b, next(seed));
            b.push((i + j) as u8);
            if tag == 0 {
                let data = match (i + j) % 7 {
                    0 => vec![],
                    1 => b"a\n\x00z".to_vec(),
                    2 => vec![0xff],
                    3 => vec![(i / 7) as u8],
                    4 => "β🚲".as_bytes().to_vec(),
                    5 => vec![b'a'; (next(seed) % 255) as usize],
                    _ => next(seed).to_le_bytes().to_vec(),
                };
                put(&mut b, data.len() as u32);
                b.extend(data);
            } else {
                put(&mut b, next(seed));
                let n = next(seed) % 5;
                put(&mut b, n);
                for _ in 0..n {
                    put(&mut b, next(seed));
                    b.push(next(seed) as u8);
                    for _ in 0..3 {
                        put(&mut b, next(seed));
                    }
                }
            }
        }
    }
    let at = next(seed) as usize % b.len();
    match i % 11 {
        0 => b.truncate(at),
        1 => b[at] ^= 255,
        2 => b[5..9].fill(255),
        3 => b.push(254),
        4 => b[0] ^= 1,
        5 => b[9 + 4 * nr as usize..13 + 4 * nr as usize].fill(255),
        6 => {
            b.pop();
        }
        _ => {}
    }
    b
}
fn icon(i: u32, seed: &mut u32) -> Vec<u8> {
    let a = next(seed) as i32 % 10000;
    let b = next(seed) % 100000;
    let view = match i % 13 {
        0 => "0 0 0 5",
        1 => "0 -1 3",
        2 => "1 -2 5 1e5",
        3 => "NaN 1 4 5",
        4 => "0 0 1 1,",
        _ => "0 0 24 24",
    };
    let rule = match i % 7 {
        0 => "evenodd:",
        1 => "bad:",
        _ => "",
    };
    let path = match i % 17 {
        0 => format!("M{a}.{b},0 l1 2 Z"),
        1 => format!("M0 -0; M{a} {b}z"),
        2 => format!("M.5 2 C 3 4 1 2 {b} {a}"),
        3 => format!("M{a},2h3V-1,"),
        4 => format!("M1 1q2 3 {a} 4t1 2"),
        5 => format!("M{a}e20 {b}e-8"),
        6 => format!("M{a},1m5 7zZ"),
        7 => format!("M{a}.{b} 2; ; L0,1"),
        8 => format!("M{a}z"),
        9 => format!("M{a} {b};\u{2003}M3 4\r\n"),
        10 => format!("M{a},.2Q2 3 4 5;"),
        11 => format!("M{a} 0a2 2 0 0 1 4 0"),
        12 => String::new(),
        _ => format!("M{a} {b} L1 2"),
    };
    let mut v = format!("icon|sf|{view}|{rule}{path}|art").into_bytes();
    if i % 19 == 0 {
        let at = next(seed) as usize % v.len();
        v[at] = (i / 19) as u8;
    }
    if i % 401 == 0 {
        v = [
            b"heart".as_slice(),
            b"sf/heart.fill",
            b"unknown",
            b"plus",
            b"arrow-left",
        ][(i as usize / 401) % 5]
            .to_vec();
    }
    v
}
#[test]
fn ah_generated() {
    let mode = std::env::var("AH_MODE").unwrap();
    if mode == "capture" {
        return;
    }
    let path = std::env::var("AH_RESULTS").unwrap();
    let mut seed = 0x4513bfea;
    let mut out = [0u32; 512];
    if mode == "bench" {
        let b = frame(1, 9, &mut seed);
        use crate::vectors::{VectorPartOverride, VectorTail, VectorTailRow};
        fn capacity(t: &VectorTail) -> usize {
            t.removals.capacity() * 4
                + t.upserts.capacity() * std::mem::size_of::<VectorTailRow>()
                + t.upserts
                    .iter()
                    .map(|r| r.overrides.capacity())
                    .sum::<usize>()
                    * std::mem::size_of::<VectorPartOverride>()
        }
        let reference = crate::vectors::orig_decode(&b).unwrap();
        let actual = decoded::decode_vector_tail(&b).unwrap();
        assert_eq!(reference, actual);
        assert!(!reference.upserts.is_empty());
        let mut data = format!(
            "exvc-owned pairs=9 iterations=100000 input_bytes={} rust_result_bytes={} k_result_bytes={} k_draft_bytes={}\n",
            b.len(), capacity(&reference), capacity(&actual), 4 * k::ah_media_reserve(1, b.len() as u32, 0).unwrap()
        );
        let run = |decode: fn(&[u8]) -> Option<VectorTail>| {
            let t = std::time::Instant::now();
            for _ in 0..100000 {
                black_box(decode(black_box(&b)).unwrap());
            }
            t.elapsed().as_nanos()
        };
        let rust = crate::vectors::orig_decode;
        let laser = decoded::decode_vector_tail;
        for i in 0..9 {
            let (r, k) = if i % 2 == 0 {
                (run(rust), run(laser))
            } else {
                let k = run(laser);
                (run(rust), k)
            };
            data += &format!("{i} {r} {k} {}\n", run(rust));
        }
        std::fs::write(path, data).unwrap();
        return;
    }
    let mut stats = [[0; 2]; 4];
    let mut view = vec![0; 16384];
    let mut d = view.clone();
    let mut result = vec![0; 65536];
    let mut rows = vec![0; 16384];
    let mut cmds = rows.clone();
    for i in 0..1000000 {
        for tag in 0..3 {
            let b = frame(tag, i, &mut seed);
            let (expect, n) = match tag {
                0 => (
                    crate::video::orig_decode(&b).as_ref().map(answer::video),
                    k::ah_video_decode_video_tail(&b, &mut out),
                ),
                1 => (
                    crate::vectors::orig_decode(&b).as_ref().map(answer::vector),
                    k::ah_vectors_decode_vector_tail(&b, &mut out),
                ),
                _ => (
                    crate::transforms::orig_decode(&b)
                        .as_ref()
                        .map(answer::transform),
                    k::ah_transforms_decode_transform_tail(&b, &mut out),
                ),
            };
            let n = n.unwrap() as usize;
            assert_eq!(
                out.get(..n),
                Some(expect.as_deref().unwrap_or(&[])),
                "tag={tag} {i} {b:?}"
            );
            stats[tag][usize::from(expect.is_some())] += 1;
        }
        let b = icon(i, &mut seed);
        let expect = std::str::from_utf8(&b)
            .ok()
            .and_then(crate::symbols::orig_encode);
        let n =
            k::ah_symbols_encode_symbol(&b, &mut view, &mut d, &mut rows, &mut cmds, &mut result)
                .unwrap() as usize;
        assert_eq!(
            result.get(..n),
            Some(expect.as_deref().unwrap_or("").as_bytes()),
            "icon {i} {}",
            String::from_utf8_lossy(&b)
        );
        stats[3][usize::from(expect.is_some())] += 1;
    }
    let mut metrics = String::new();
    for (tag, [no, yes]) in ["video", "vector", "transform", "symbol"]
        .into_iter()
        .zip(stats)
    {
        metrics += &format!("{tag} {} {yes} {no}\n", yes + no);
    }
    std::fs::write(path, metrics).unwrap();
}
