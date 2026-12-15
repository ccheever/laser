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
        let before = wire(&a);
        let seen = a.admit(Player(pl), slot, p, owned);
        let after = wire(&a);
        let anchor = a.slot_anchor(Player(pl), view, slot);
        assert_eq!(Anchors::read(&mut Reader::new(&after)).unwrap(), a);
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
    }
    a.primary.push(ContactAnchor(Player(1), 5, [42, -9]));
    let mut encoded = wire(&a);
    println!("ANCHOR {} true", hex(&encoded));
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
    ] {
        let mut v = encoded.clone();
        v[index] = value;
        let ok = Anchors::read(&mut Reader::new(&v)).is_ok();
        println!("ANCHOR {} {ok}", hex(&v));
    }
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
