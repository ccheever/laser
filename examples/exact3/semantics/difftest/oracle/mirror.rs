use crate::{dt_mirror_adapter::Mirror as K, mirror::Mirror, rng::Rng};
use exact_core::SlotId;
use serde_json::json;

fn word(b: &mut Vec<u8>, n: u32) {
    b.extend(n.to_le_bytes());
}
fn blob(b: &mut Vec<u8>, s: &[u8]) {
    word(b, s.len() as u32);
    b.extend(s);
}

fn children(index: u32, rem: u32, slots: &[u32]) -> Vec<u8> {
    let mut b = vec![9];
    for x in [1, 2, index, rem, slots.len() as u32] {
        word(&mut b, x);
    }
    for &slot in slots {
        word(&mut b, slot);
        word(&mut b, 255);
    }
    b
}
fn node(raw: u8, slot: u32, text: &[u8], id: &[u8], kind: u8) -> Vec<u8> {
    let tag = raw & 15;
    if tag == 9 {
        return children(0, 0, &[2, 3]);
    }
    let mut b = vec![raw];
    word(&mut b, slot);
    word(&mut b, raw as u32 + 10);
    if tag != 3 && tag != 8 {
        blob(&mut b, text);
        if matches!(tag, 4 | 5 | 7) {
            b.extend([0; 38]);
            if raw & 64 != 0 {
                b.extend([144, 0, 0, 0, 0]);
                b.extend([0; 7]);
                b.push(23);
                b.extend([0; 8]);
            }
            if raw & 32 != 0 {
                b.extend([0; 20]);
            }
            if raw & 16 != 0 {
                b.push(15);
                b.extend([0; 81]);
            }
        }
    }
    if raw & 128 != 0 {
        b.extend(0x800fu16.to_le_bytes());
        b.extend([0; 8]);
        blob(&mut b, id);
        blob(&mut b, b"");
        b.push(3);
        word(&mut b, 1);
        b.extend([0; 6]);
        b.extend(4u16.to_le_bytes());
        for v in [kind, 1, 2, 3] {
            b.extend([0, 0, v]);
            match v {
                0 => blob(&mut b, b"col"),
                1 => b.push(3),
                _ => b.extend([0; 8]),
            }
        }
    }
    if matches!(tag, 1 | 3 | 4) {
        word(&mut b, 0);
    }
    b
}

fn trace(changes: Vec<Vec<u8>>) -> serde_json::Value {
    let mut original = Mirror::default();
    let mut cases = vec![];
    for packet in changes {
        let error = original.apply(&packet).err();
        let rows: Vec<_> = original
            .preorder()
            .into_iter()
            .map(|(id, s)| json!([id.slot, id.generation, s]))
            .collect();
        let ids: Vec<_> = (0..5)
            .map(|slot| {
                original.test_id(SlotId {
                    slot,
                    generation: 0,
                })
            })
            .collect();
        cases.push(json!([packet, error, rows, ids]));
    }
    json!(cases)
}

pub fn vectors() -> serde_json::Value {
    let seed = node(129, 1, b"root", b"id", 0);
    let rich = node(244, 1, "🍏".as_bytes(), b"view", 0);
    let mut past = node(1, 1, b"", b"", 0);
    let at = past.len() - 4;
    past[at] = 1;
    assert!(std::panic::catch_unwind(|| Mirror::default().apply(&past)).is_err());
    assert!(std::panic::catch_unwind(|| K::default().apply(&past)).is_err());
    let mut layout = node(68, 1, b"", b"", 0);
    layout[63] = 0;
    layout.drain(64..72);
    let mut cases = vec![
        trace(vec![layout]),
        trace(vec![
            node(129, 3, b"third", b"3", 0),
            seed.clone(),
            node(134, 4, b"fourth", b"4", 0),
            children(0, 0, &[2, 4]),
            node(2, 3, b"short", b"", 0),
            node(130, 1, b"changed", b"one", 0),
            seed[..26].to_vec(),
            seed[..31].to_vec(),
        ]),
        trace(vec![
            seed.clone(),
            node(134, 2, b"child", b"two", 0),
            node(7, 3, b"x", b"", 0),
            children(0, 0, &[2, 3]),
            children(0, 2, &[3, 2, 4]),
            node(2, 2, b"renewed", b"", 0),
            node(8, 3, b"", b"", 0),
            children(1, 1, &[]),
            children(3, 0, &[]),
            node(3, 2, b"", b"", 0),
            node(3, 1, b"", b"", 0),
        ]),
        trace(vec![
            rich.clone(),
            node(130, 1, b"x", b"\xff", 0),
            node(133, 1, b"x", b"id", 4),
            node(5, 1, b"\xff", b"", 0),
            node(130, 1, b"", b"", 0),
            node(2, 1, b"abc", b"", 0),
        ]),
        trace(vec![
            seed.clone(),
            node(1, 2, b"second", b"", 0),
            node(3, 1, b"", b"", 0),
            node(3, 2, b"", b"", 0),
            node(130, 4, b"x", b"gone", 0),
            node(8, 4, b"", b"", 0),
        ]),
        trace(vec![[
            seed.clone(),
            node(6, 2, b"kid", b"", 0),
            children(0, 0, &[2]),
            vec![11],
        ]
        .concat()]),
    ];
    for b in [&rich, &children(0, 0, &[2, 3])] {
        for i in [
            0,
            1,
            2,
            5,
            8,
            9,
            10,
            12,
            13,
            16,
            17,
            18,
            53,
            54,
            55,
            59,
            60,
            66,
            67,
            68,
            69,
            71,
            73,
            75,
            79,
            92,
            96,
            97,
            145,
            146,
            166,
            177,
            178,
            180,
            185,
            196,
            200,
            211,
            213,
            218,
            b.len() - 1,
            b.len(),
        ] {
            if i <= b.len() {
                cases.push(trace(vec![b[..i].to_vec()]));
            }
        }
    }
    for raw in [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20, 36, 68, 132, 244, 245, 247, 255,
    ] {
        cases.push(trace(vec![node(raw, 1, b"A", b"id", 0)]));
    }
    json!(cases)
}

pub fn generated() -> usize {
    let mut checked = 0;
    let mut r = Rng::new(0x77ca8bac);
    for i in 0..1_000_000 {
        checked += 1;
        let mut original = Mirror::default();
        let mut k = K::default();
        let raw = i as u8;
        let slot = if raw & 15 == 9 { 1 } else { r.below(4) as u32 };
        let text = *r.pick(&[b"".as_slice(), b"text", b"\xff", "\0ä果".as_bytes(), b"x"]);
        let id = *r.pick(&[b"".as_slice(), b"id", b"\xff", b"other"]);
        let mut packet = node(raw, slot, text, id, r.below(6) as u8);
        let seed = node(129, 1, b"hello", b"old", 0);
        if r.chance(1, 2) {
            let truncate = r.range(0, packet.len());
            packet.truncate(truncate);
        } else if raw & 15 == 9 && r.chance(1, 2) {
            packet = children(r.below(3) as u32, r.below(3) as u32, &[2, 4]);
        }
        // Use valid splice indices for root insertion. Invalid inserts
        // panic in the original and are exercised separately.
        for b in [&seed, &packet] {
            let expected = original.apply(b);
            assert_eq!(k.apply(b), expected, "apply {i}: {b:?}");
            assert_eq!(k.preorder(), original.preorder(), "preorder {i}: {b:?}");
            for slot in [slot, 1, 5] {
                let id = SlotId {
                    slot,
                    generation: 4,
                };
                assert_eq!(k.test_id(id), original.test_id(id), "id {i}: {b:?}");
            }
        }
    }
    checked
}
