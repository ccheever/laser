use crate::{
    ah_nv_answers::{decoded, parts},
    native_views::{original_decode, original_split, NATIVE_VIEW_TAIL_MAGIC},
};
use std::hint::black_box;
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
fn roll(x: &mut u32) -> u32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x
}
fn content(i: u32, seed: &mut u32) -> Vec<u8> {
    match i % 11 {
        0 => vec![],
        1 => vec![0],
        2 => vec![b'a', 0],
        3 => "a\0{\n\"key\": [true,null]}".as_bytes().to_vec(),
        4 => vec![0, 0, (i / 11) as u8],
        5 => "🚲\0α\0字".as_bytes().to_vec(),
        6 => vec![0xff],
        7 => vec![b' '; (roll(seed) % 100) as usize],
        8 => vec![(i / 11) as u8, 0, b'\n'],
        _ => roll(seed).to_le_bytes().to_vec(),
    }
}
fn frame(i: u32, seed: &mut u32) -> Vec<u8> {
    let mut v = NATIVE_VIEW_TAIL_MAGIC.to_le_bytes().to_vec();
    v.push(if i % 7 == 0 {
        (i / 7) as u8
    } else {
        (i % 2) as u8
    });
    let rem = roll(seed) % 4;
    v.extend(rem.to_le_bytes());
    for j in 0..rem {
        let id = if i % 17 == 0 { 0 } else { j };
        v.extend(id.to_le_bytes());
    }
    let count = roll(seed) % 5;
    v.extend(count.to_le_bytes());
    for j in 0..count {
        let id = match i % 7 {
            0 => 0,
            1 => j,
            2 => u32::MAX,
            _ => roll(seed),
        };
        v.extend(id.to_le_bytes());
        for offset in 0..2 {
            let b = content(i + 3 * j + offset, seed);
            v.extend((b.len() as u32).to_le_bytes());
            v.extend(b);
        }
    }
    let at = roll(seed) as usize % v.len();
    match i % 13 {
        0 => v.truncate(at),
        1 => v[at] ^= 255,
        2 => v[5..9].fill(255),
        3 => v.push(0),
        4 => v[0] = 0,
        5 => v[9 + 4 * rem as usize..13 + 4 * rem as usize].fill(255),
        _ => {}
    }
    v
}
#[test]
fn ah_generated() {
    let path = std::env::var("AH_RESULTS").unwrap();
    let mode = std::env::var("AH_MODE").unwrap();
    if mode == "capture" {
        return;
    }
    let mut seed = 0x9b42c231;
    let mut dst = [0; 48];
    let mut keys = [0; 8];
    let mut order = [0; 8];
    if mode == "bench" {
        let s = "native-map\0{\"name\":\"map\",\"size\":12}";
        let mut data = String::new();
        for _ in 0..9 {
            let t = std::time::Instant::now();
            for _ in 0..200000 {
                black_box(original_split(black_box(s)));
            }
            let rust = t.elapsed().as_nanos();
            let t = std::time::Instant::now();
            for _ in 0..200000 {
                black_box(k::ah_nv_split(black_box(s.as_bytes())).unwrap());
            }
            data += &format!("{rust} {}\n", t.elapsed().as_nanos());
        }
        std::fs::write(path, data).unwrap();
        return;
    }
    let mut stats = [[0; 2]; 2];
    for i in 0..1_000_000 {
        let b = content(i, &mut seed);
        let want = std::str::from_utf8(&b).ok().map(|s| {
            let (t, p) = original_split(s);
            parts(s, t, p)
        });
        assert_eq!(
            k::ah_nv_split(&b).unwrap(),
            want.unwrap_or(u64::MAX),
            "split {i} {b:?}"
        );
        stats[0][usize::from(want.is_some())] += 1;
        let data = frame(i, &mut seed);
        let want = original_decode(&data).as_ref().map(decoded);
        let n = k::ah_native_views_decode_native_views_tail(&data, &mut dst, &mut keys, &mut order)
            .unwrap() as usize;
        assert_eq!(
            dst.get(..n),
            Some(want.as_deref().unwrap_or(&[])),
            "decode {i} {data:?}"
        );
        stats[1][usize::from(want.is_some())] += 1;
    }
    let mut m = String::new();
    for (name, [no, yes]) in ["split", "decode"].into_iter().zip(stats) {
        m += &format!("{name} {} {yes} {no}\n", yes + no);
    }
    std::fs::write(path, m).unwrap()
}
