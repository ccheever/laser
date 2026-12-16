mod development {
    pub use exact_game_core::development::{DELIVERY, PREFIX};
    pub fn topic_reserved(topic: &str) -> bool {
        let answer = exact_game_core::development::topic_reserved(topic);
        let mut line = format!("{} ", u8::from(answer));
        for b in topic.bytes() {
            line.push_str(&format!("{b:02x}"));
        }
        println!("VECTOR {line}");
        answer
    }
}
mod delivery {
    use crate::development;
    include!("delivery.rs");
}

#[test]
fn boundaries() {
    for n in 0..=10 {
        development::topic_reserved(&development::PREFIX[..n]);
    }
    let mut x = 4321u32;
    for _ in 0..32 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut topic = format!("exact.dev/λ{x}").into_bytes();
        topic[x as usize % 10] = ((x >> 24) & 127) as u8;
        development::topic_reserved(std::str::from_utf8(&topic).unwrap());
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
mod tags {
    mod data {
        pub use data::decode;
        use exact_game_core::{data, InputKind};
        pub fn encode(kind: &InputKind) -> Vec<u8> {
            let bytes = data::encode(kind);
            let cancel = kind
                .cancelled_pointer()
                .as_ref()
                .map(data::encode)
                .unwrap_or_default();
            let name = match kind {
                InputKind::Pressed(_) => "Pressed",
                InputKind::Released(_) => "Released",
                InputKind::Axis(..) => "Axis",
                InputKind::Pointer(_) => "Pointer",
                InputKind::Arguments(_) => "Arguments",
                InputKind::Message(_) => "Message",
                InputKind::Content { .. } => "Content",
            };
            println!(
                "KIND {} {} {}",
                name,
                crate::hex(&bytes),
                crate::hex(&cancel)
            );
            bytes
        }
    }
    include!("tags.rs");

    #[test]
    fn more_kinds() {
        for kind in [
            InputKind::Pressed("水".into()),
            InputKind::Released(String::new()),
            InputKind::Axis("".into(), [-0.0, f32::NAN]),
            InputKind::Message(Inbound {
                topic: "exact.dev/".into(),
                payload: vec![0, 255],
            }),
            InputKind::Content {
                resource: u64::MAX,
                digest: 1,
            },
        ] {
            data::encode(&kind);
        }
    }
}

use exact_game_core::{
    data::{DecodeError, Reader, Writer},
    Data, Player, Pointer, PointerPhase,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]
struct ContactAnchor(Player, u32, [i32; 2]);

#[path = "contacts.rs"]
mod contacts;
use contacts::{Anchors, ContactSlot};

fn wire(a: &Anchors) -> Vec<u8> {
    let mut w = Writer::new();
    a.write(&mut w);
    w.into_bytes()
}

#[test]
fn logical_contacts() {
    use exact_game_core::{data, Ray};
    use ContactSlot::*;
    use PointerPhase::*;
    let mut a = Anchors::default();
    let step = |a: &mut Anchors, i: usize, pl: u8, view: u32, slot: ContactSlot, phase: PointerPhase, owned: bool| {
        let p = Pointer {
            position: [i as i32, -5],
            view_size: [64, 9],
            view,
            phase,
            ray: (i % 2 == 0).then_some(Ray {
                origin: [1, -1, 0],
                direction: [0, 0, i32::MIN],
            }),
        };
        let before = wire(a);
        let seen = a.admit(Player(pl), slot, p, owned);
        let after = wire(a);
        let anchor = a.slot_anchor(Player(pl), view, slot);
        assert_eq!(Anchors::read(&mut Reader::new(&after)).unwrap(), *a);
        println!(
            "SLOT {} {} {} {} {} {} {} {} {} {}",
            crate::hex(&before),
            crate::hex(&data::encode(&p)),
            pl,
            slot as u32,
            owned,
            seen,
            crate::hex(&after),
            view,
            anchor.is_some(),
            anchor.unwrap_or_default()[0]
        );
    };
    for (i, (pl, view, slot, phase, owned)) in [
        (2, 1, Second, Move, true),
        (2, 1, Second, Down, false),
        (2, 1, Second, Down, true),
        (2, 1, First, Down, true),
        (0, 7, First, Down, true),
        (0, 7, First, Move, false),
        (2, 1, Second, Move, true),
        (2, 1, Second, Up, true),
        (0, 7, First, Cancel, true),
        (2, 1, First, Up, true),
        (2, 1, First, Up, true),
    ]
    .into_iter()
    .enumerate()
    {
        step(&mut a, i, pl, view, slot, phase, owned);
    }
    // Keys of different players must not collide for views of 2^31 and
    // above, and the bytes of every primary anchor follow each slot edit.
    for (i, (pl, view, slot, phase, owned)) in [
        (0, 0x8000_0000, First, Down, true),
        (1, 0, First, Down, false),
        (0, u32::MAX, Second, Down, true),
        (1, 0, First, Move, true),
        (0, 0x8000_0000, First, Up, true),
        // Same view and slot for two players.
        (5, 9, First, Down, true),
        (6, 9, First, Down, false),
        (5, 9, First, Move, true),
        (6, 9, First, Up, true),
        (5, 9, First, Cancel, true),
    ]
    .into_iter()
    .enumerate()
    {
        step(&mut a, 20 + i, pl, view, slot, phase, owned);
    }
    let crossed = wire(&a);
    anchor(&crossed);
    for (pl, view, slot) in [(1, 0, First), (0, u32::MAX, Second)] {
        step(&mut a, 30, pl, view, slot, PointerPhase::Cancel, true);
    }
    a.primary.push(ContactAnchor(Player(1), 5, [42, -9]));
    a.primary.push(ContactAnchor(Player(3), 6, [-1, 7]));
    // With primary anchors present: insert, update and release the only slot.
    for (i, phase) in [Down, Move, Up].into_iter().enumerate() {
        step(&mut a, 40 + i, 4, 9, Second, phase, i != 1);
    }
    a.primary.pop();
    let mut encoded = wire(&a);
    anchor(&encoded);
    let mut extended = encoded.clone();
    extended.extend_from_slice(&0u32.to_le_bytes());
    let restored = Anchors::read(&mut Reader::new(&extended)).unwrap();
    println!("TRIM {} {}", hex(&extended), hex(&wire(&restored)));
    let p = Pointer {
        position: [1, 2],
        view_size: [3, 4],
        view: 5,
        phase: Down,
        ray: None,
    };
    a.admit(Player(1), First, p, true);
    a.admit(Player(1), Second, p, false);
    encoded = wire(&a);
    for (index, value) in [
        (0, 1),
        (21 + 25, 2),
        (21 + 39 + 1, 0),
        (21 + 24 + 5, 9),
        (21 + 1, 2),
        // The owned byte of each held contact is a Data bool.
        (21 + 38, 2),
        (21 + 39 + 38, 255),
        (21 + 39 + 38, 1),
    ] {
        let mut v = encoded.clone();
        v[index] = value;
        anchor(&v);
    }
    // Two held contacts of different players whose views differ by 2^31,
    // in both orders.
    let mut b = Anchors::default();
    for (pl, view) in [(0u8, 0x8000_0000u32), (1, 0)] {
        let p = Pointer { position: [1, 2], view_size: [3, 4], view, phase: Down, ray: None };
        b.admit(Player(pl), First, p, true);
    }
    let ordered = wire(&b);
    anchor(&ordered);
    let mut trailing = ordered.clone();
    trailing.push(0);
    anchor(&trailing);
    let mut swapped = ordered[..8].to_vec();
    swapped.extend_from_slice(&ordered[8 + 39..]);
    swapped.extend_from_slice(&ordered[8..8 + 39]);
    anchor(&swapped);
    // One player's contacts that a key read one byte off would reorder:
    // views 1 and 2 (low byte only), one view whose view sizes differ in
    // the top byte, and player 3's slots across views 0 and 1.
    for contacts in [
        [(2u8, 1u32, Second, 4u32), (2, 2, First, 4)],
        [(2, 7, First, 0xFF00_0000), (2, 7, Second, 4)],
        [(3, 0, Second, 4), (3, 1, First, 4)],
    ] {
        let mut c = Anchors::default();
        for (pl, view, slot, height) in contacts {
            let p = Pointer { position: [1, 2], view_size: [3, height], view, phase: Down, ray: None };
            c.admit(Player(pl), slot, p, true);
        }
        anchor(&wire(&c));
    }
}

// Rust's Debug text of the anchor rows, compact and pretty. The adapter's
// rows are K's, and K writes this text for them.
#[test]
fn anchors_debug() {
    use exact_game_core::Ray;
    let mut a = Anchors::default();
    a.primary.push(ContactAnchor(Player(255), u32::MAX, [i32::MIN, 7]));
    let mut p = Pointer { position: [-30, 40], view_size: [5, u32::MAX], view: 9, phase: PointerPhase::Down, ray: None };
    assert!(a.admit(Player(1), ContactSlot::Second, p, true));
    p.position = [-3, 4];
    p.phase = PointerPhase::Move;
    p.ray = Some(Ray { origin: [1, -2, 3], direction: [0, i32::MIN, -1] });
    assert!(a.admit(Player(1), ContactSlot::Second, p, false));
    let q = Pointer { position: [0, 0], view_size: [0, 0], view: 0, phase: PointerPhase::Down, ray: None };
    assert!(!a.admit(Player(0), ContactSlot::First, q, false));
    assert_eq!(format!("{a:?}"), "Anchors { primary: [ContactAnchor(Player(255), 4294967295, [-2147483648, 7])], slots: [HeldContact { player: Player(0), slot: First, pointer: Pointer { position: [0, 0], view_size: [0, 0], view: 0, phase: Down, ray: None }, anchor: [0, 0], owned: false }, HeldContact { player: Player(1), slot: Second, pointer: Pointer { position: [-3, 4], view_size: [5, 4294967295], view: 9, phase: Move, ray: Some(Ray { origin: [1, -2, 3], direction: [0, -2147483648, -1] }) }, anchor: [-30, 40], owned: true }] }");
    assert_eq!(format!("{a:#?}"), "Anchors {\n    primary: [\n        ContactAnchor(\n            Player(\n                255,\n            ),\n            4294967295,\n            [\n                -2147483648,\n                7,\n            ],\n        ),\n    ],\n    slots: [\n        HeldContact {\n            player: Player(\n                0,\n            ),\n            slot: First,\n            pointer: Pointer {\n                position: [\n                    0,\n                    0,\n                ],\n                view_size: [\n                    0,\n                    0,\n                ],\n                view: 0,\n                phase: Down,\n                ray: None,\n            },\n            anchor: [\n                0,\n                0,\n            ],\n            owned: false,\n        },\n        HeldContact {\n            player: Player(\n                1,\n            ),\n            slot: Second,\n            pointer: Pointer {\n                position: [\n                    -3,\n                    4,\n                ],\n                view_size: [\n                    5,\n                    4294967295,\n                ],\n                view: 9,\n                phase: Move,\n                ray: Some(\n                    Ray {\n                        origin: [\n                            1,\n                            -2,\n                            3,\n                        ],\n                        direction: [\n                            0,\n                            -2147483648,\n                            -1,\n                        ],\n                    },\n                ),\n            },\n            anchor: [\n                -30,\n                40,\n            ],\n            owned: true,\n        },\n    ],\n}");
}

// Rust's answer for one anchors section: the canonical acceptance, or the
// K status class and offset of its refusal (offset unchecked for a tag).
fn anchor(v: &[u8]) {
    let mut reader = Reader::new(v);
    let result = Anchors::read(&mut reader).and_then(|a| reader.finish().map(|_| a));
    let (code, at) = match &result {
        Ok(_) => (0, 0),
        Err(DecodeError::End { at }) => (1, *at as u32),
        Err(DecodeError::Invalid { at, what }) => (
            match *what {
                "a length within the bytes" | "a count within the bytes" => 2,
                "UTF-8" => 3,
                "a bool" => 4,
                "the end of the value" => 8,
                "held contact slots must be unique, ordered and down" => 10,
                other => panic!("{other}"),
            },
            *at as u32,
        ),
        Err(e @ DecodeError::UnknownVariant { tag, .. }) => {
            let bytes = tag.to_le_bytes();
            let slot = exact_game_core::data::decode::<ContactSlot>(&bytes).err();
            let phase = exact_game_core::data::decode::<PointerPhase>(&bytes).err();
            (if slot.as_ref() == Some(e) { 5 } else if phase.as_ref() == Some(e) { 6 } else { panic!("{e:?}") }, u32::MAX)
        }
        Err(e) => panic!("{e:?}"),
    };
    println!("ANCHOR {} {} {code} {at}", hex(v), result.is_ok());
}

#[test]
fn capsule_cases() {
    use exact_game_core::{development::capsule_input, Inbound, InputEvent, InputKind, Tick};
    for kind in [
        InputKind::Message(Inbound {
            topic: "exact.dev/".into(),
            payload: vec![0],
        }),
        InputKind::Message(Inbound {
            topic: "exact.dev?".into(),
            payload: vec![],
        }),
        InputKind::Arguments(b"exact.dev/".to_vec()),
    ] {
        let event = InputEvent {
            at: Tick(0),
            player: Player(0),
            kind,
        };
        let code = capsule_input(&event)
            .err()
            .map(|e| e.data.code)
            .unwrap_or("");
        let (tag, topic) = match event.kind {
            InputKind::Message(m) => (5, m.topic),
            InputKind::Arguments(b) => (4, String::from_utf8(b).unwrap()),
            _ => unreachable!(),
        };
        println!(
            "CAP {} {} {}",
            hex(topic.as_bytes()),
            tag,
            if code.is_empty() {
                0
            } else {
                code[1..].parse::<u32>().unwrap()
            }
        );
    }
}
