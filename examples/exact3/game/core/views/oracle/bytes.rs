#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("BYTES_ABI"));
}

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

fn check(i: u32, seed: &mut u32) {
    // All byte values, complete and truncated scalars, empty parts,
    // combining forms, interior NUL and mixed control characters.
    let mut name = [0u8; 64];
    let mut n = (next(seed) >> 16) as usize % 65;
    let parts: &[&[u8]] = &[
        b"",
        b"\x00",
        b"\r\n",
        b"\t",
        b"[]",
        b"a",
        "π".as_bytes(),
        "界".as_bytes(),
        "🦕".as_bytes(),
        "e\u{301}".as_bytes(),
        b"\xf0\x80",
        b"\xed\xa0",
        b"\xff",
    ];
    if i < 256 {
        name[0] = i as u8;
        n = 1;
    } else if i % 4 == 0 {
        for x in &mut name[..n] {
            *x = (next(seed) >> 24) as u8;
        }
    } else {
        let mut at = 0;
        for _ in 0..32 {
            let count = if i % 3 == 0 {
                parts.len()
            } else {
                parts.len() - 3
            };
            let part = parts[(next(seed) >> 16) as usize % count];
            let end = (at + part.len()).min(n);
            name[at..end].copy_from_slice(&part[..end - at]);
            at = end;
            if at == n {
                break;
            }
        }
        n = at;
    }
    let input = &name[..n];
    let valid = std::str::from_utf8(input).is_ok();
    let mut table = [0u32; 12];
    let mut stored = [0u8; 66];
    stored[..2].copy_from_slice(b"ok");
    table[1] = 2;
    let fits = i % 5 != 0 || n == 0;
    let cap = 2 + n - (!fits as usize);
    let coord = f32::from_bits(match i % 16 {
        0 => 0xffffffff,
        1 => 0x7f800001,
        2 => 0x7fa00000,
        3 => 0xff800001,
        4 => 0x7fc00001,
        5 => 0x80000000,
        _ => *seed,
    });
    let status =
        k::gc_views_anchor_store(&mut table, &mut stored[..cap], 1, 2, input, coord, 2., 3., 4.)
            .unwrap();
    assert_eq!(
        status,
        if !valid {
            1
        } else if fits {
            0
        } else {
            2
        },
        "store {i} {input:?}"
    );
    if status == 0 {
        if coord.is_nan() {
            assert!(f32::from_bits(table[8]).is_nan(), "anchor NaN {i}");
        } else {
            assert_eq!(table[8], coord.to_bits(), "anchor x {i}");
        }
        assert_eq!(&stored[2..2 + n], input, "{i} {input:?}");
    } else {
        assert_eq!(table[6], 0, "{i} {input:?}");
    }
    let mut query = name;
    if n != 0 && i % 3 == 1 {
        query[n - 1] ^= 1;
    }
    let word = &query[..n];
    let want = if word == b"ok" {
        0
    } else if status == 0 && input == word {
        6
    } else {
        u32::MAX
    };
    let used = if status == 0 { 2 + n as u32 } else { 2 };
    assert_eq!(
        k::gc_views_anchor_find(&table, &stored, 1 + u32::from(status == 0), used, word).unwrap(),
        want,
        "find {i} {input:?} {word:?}"
    );
    let other = if i % 7 == 0 { &word[..n / 2] } else { word };
    assert_eq!(
        k::gc_views_same_save(input, other).unwrap(),
        input == other,
        "save {i} {input:?} {other:?}"
    );
    let mut dst = [0u8; 72];
    let m = k::gc_views_test_channel(&mut dst[..cap + 6], input, i).unwrap();
    let mut bytes = Vec::new();
    if valid && fits {
        bytes.extend((n as u32).to_le_bytes());
        bytes.extend(input);
        bytes.extend(i.to_le_bytes());
    }
    assert_eq!(m as usize, bytes.len(), "channel {i} {input:?}");
    assert_eq!(
        &dst[..m as usize],
        bytes.as_slice(),
        "ordinal {i} {input:?}"
    );
    let id = ((next(seed) as u64) << 32) | next(seed) as u64;
    let known = i % 7 != 4;
    let len = if i % 6 == 0 {
        17
    } else if i % 6 == 1 {
        18
    } else {
        cap - 2
    };
    let text = if !known {
        Some(format!("{id:#018x}").into_bytes())
    } else if valid {
        Some(input.to_vec())
    } else {
        None
    };
    let size = k::gc_views_look_name(known, input, id, &mut dst[..len]).unwrap();
    if let Some(expected) = text.filter(|x| x.len() <= len) {
        assert_eq!(size as usize, expected.len(), "look {i} {input:?}");
        assert_eq!(
            &dst[..size as usize],
            expected.as_slice(),
            "look {i} {input:?}"
        );
    } else {
        assert_eq!(size, u32::MAX, "refusal {i} {input:?}");
    }
}
fn main() {
    let mut seed = 0x9be49172;
    let mut checked = 0;
    for i in 0..1_000_000 {
        check(i, &mut seed);
        checked += 1;
    }
    println!("{checked} anchor_store anchor_find same_save ordered_instance look_name");
}
