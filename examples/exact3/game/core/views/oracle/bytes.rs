#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("BYTES_ABI"));
}

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

include!("float.rs");

fn ordinal(i: u32, raw: &[u8]) {
    use exact_game_core::{Entity, Owner};
    let mut key = Vec::with_capacity(raw.len() + 9);
    key.extend((raw.len() as u32).to_le_bytes());
    key.extend(raw);
    key.extend(
        match i % 5 {
            0 => u32::MAX,
            1 => 0,
            _ => i,
        }
        .to_le_bytes(),
    );
    let mut channel = std::str::from_utf8(raw).unwrap_or("invalid");
    let instance = i % 17 != 0;
    match (i / 5) % 10 {
        0 => key[..4].copy_from_slice(&u32::MAX.to_le_bytes()),
        1 => key.truncate(i as usize % key.len()),
        2 => key.push(0xff),
        3 => channel = "different",
        4 => key.truncate(key.len() - 1 - (i as usize % 4)),
        5 => key[..4].copy_from_slice(&0u32.to_le_bytes()),
        _ => {}
    }
    let owner = if instance {
        Owner::Instance {
            scope: (0, u32::MAX),
            key: key.as_slice().into(),
        }
    } else {
        Owner::Entity(Entity {
            index: i,
            generation: 0,
        })
    };
    let expected = owner
        .ordered_ordinal(channel)
        .map_or(0, |x| (1u64 << 32) | x as u64);
    assert_eq!(
        k::gc_owner_ordered_ordinal(instance, &key, channel.as_bytes()).unwrap(),
        expected,
        "ordinal {i} {owner:?} {channel:?}"
    );
}

// Feed arbitrary canonical key bytes, even non-text, through the same
// request loop as the proof. Construct Rust owners independently.
fn proof(i: u32, name: &[u8]) {
    use exact_game_core::Owner;
    let mut other = name.to_vec();
    if i % 7 == 1 {
        other.push(0);
    }
    if i % 7 == 2 && !other.is_empty() {
        other[0] ^= 1;
    }
    let mut keys = name.to_vec();
    keys.extend(&other);
    let alpha = (0, u32::MAX);
    let beta = (u32::from(i % 17 == 0), u32::MAX);
    let left = Owner::Instance {
        scope: alpha,
        key: name.into(),
    };
    let right = Owner::Instance {
        scope: beta,
        key: other.as_slice().into(),
    };
    let changed = u64::from(i % 11);
    let serial = changed + u64::from(i % 3 == 0);
    let second = changed + u64::from(i % 5 == 0);
    let other_changed = changed + u64::from(i % 19 == 0);
    let now = u64::from(i).wrapping_mul(0x9e3779b97f4a7c15);
    let newer = now ^ u64::from(i % 13 == 0);
    let before = (i % 4 != 0).then_some(!now);
    let prior = (i % 6 != 0).then_some(!now ^ u64::from(i % 2 == 0));
    let expected = left != right
        || changed != other_changed
        || now != newer
        || before.filter(|_| changed == serial) != prior.filter(|_| other_changed == second);
    let n = name.len() as u64;
    let mut a = [
        1,
        u64::from(alpha.1),
        n,
        77,
        1,
        changed,
        0,
        0,
        0,
        u64::from(before.is_some()),
    ];
    let mut b = [
        1,
        (u64::from(beta.0) << 32) | u64::from(beta.1),
        (n << 32) | other.len() as u64,
        77,
        2,
        other_changed,
        0,
        0,
        0,
        u64::from(prior.is_some()),
    ];
    let mut phase = 0;
    let different = loop {
        match k::gc_views_difference(phase, serial, second, &a, &b, &keys, &[]).unwrap() {
            1 => break false,
            2 => break true,
            4 if phase == 0 => {
                a[7] = now;
                b[7] = newer;
                phase = 1;
            }
            5 if phase == 1 => {
                assert!(
                    changed == serial && other_changed == second,
                    "hidden value {i}"
                );
                a[8] = before.unwrap();
                b[8] = prior.unwrap();
                phase = 2;
            }
            code => panic!("proof request {i} {code} {a:?} {b:?} {keys:?}"),
        }
    };
    assert_eq!(different, expected, "proof {i} {a:?} {b:?} {keys:?}");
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
    ordinal(i, input);
    proof(i, input);
    let valid = std::str::from_utf8(input).is_ok();
    let mut table = [0u32; 12];
    let mut stored = [0u8; 66];
    stored[..2].copy_from_slice(b"ok");
    table[1] = 2;
    let fits = i % 5 != 0 || n == 0;
    let cap = 2 + n - (!fits as usize);
    let rect = floats(i, seed);
    let coords = [rect.x, rect.y, rect.width, rect.height];
    let status = k::gc_views_anchor_store(
        &mut table,
        &mut stored[..cap],
        1,
        2,
        input,
        rect.x,
        rect.y,
        rect.width,
        rect.height,
    )
    .unwrap();
    let mut page = k::GcViewsPage {
        rows: 1,
        used: 2,
        ..Default::default()
    };
    let mut arena = [0u8; 66];
    arena[..2].copy_from_slice(b"ok");
    let mut rows = [k::GcViewsAnchorRow::default(); 2];
    rows[0].count = 2;
    let admitted = k::gc_views_page_store(
        &mut page,
        &mut rows[1],
        &mut arena[..cap],
        input,
        false,
        false,
        rect,
    )
    .unwrap();
    assert_eq!(
        admitted,
        if !valid {
            3
        } else if fits {
            0
        } else {
            2
        },
        "page {i} {input:?}"
    );
    assert_eq!(arena, stored, "bytes {i}");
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
        let row = rows[1];
        for (index, word) in [row.x, row.y, row.width, row.height]
            .into_iter()
            .enumerate()
        {
            same(f32::from_bits(word), coords[index], i);
            same(f32::from_bits(table[8 + index]), coords[index], i);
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
    let mut scan = k::GcViewsScan::default();
    let found = k::gc_views_page_find(&mut scan, page, &rows, &arena, word, false).unwrap();
    assert_eq!(
        found,
        match want {
            0 => 2,
            6 => 3,
            _ => 0,
        },
        "page find {i} {input:?} {word:?}"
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
    // The Rust clamp in rig_tick always uses +0 as the second max operand.
    for a in [0.0f32, -0.0] {
        for b in [0.0f32, -0.0] {
            let (size, inset) = std::hint::black_box((a, b));
            same(
                k::gc_views_extent(size, inset, inset).unwrap(),
                (size - inset - inset).max(0.0),
                0,
            );
        }
    }
    let mut seed = 0x9be49172;
    let mut checked = 0;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(text) = info.payload().downcast_ref::<String>() {
            if text.starts_with("lens ") {
                return;
            }
        }
        hook(info);
    }));
    for i in 0..1_000_000 {
        check(i, &mut seed);
        checked += 1;
    }
    println!("{checked} anchor_store anchor_find same_save ordered_instance ordered_ordinal proof_row look_name page_store page_find extent pixels lens live_project");
}
