#[allow(dead_code)]
mod cause;
mod refusal;
include!("declarations.rs");
include!("integers.rs");
use exact_game_data::refusal::Fragment;
pub struct Error(pub Fragment);
fn sample(name: &str, err: Error) {
    use exact_game_data::refusal::Argument;
    let mut numbers = [0u64; 3];
    let mut strings = [String::new(), String::new(), String::new()];
    let mut payloads: [Vec<u8>; 3] = Default::default();
    let mut tags = 0u32;
    for (i, arg) in err.0.data.arguments.iter().enumerate() {
        match arg {
            Argument::Text(t) => payloads[i].extend(t.as_bytes()),
            Argument::Owned(t) => payloads[i].extend(t.as_bytes()),
            Argument::Nested(inner) => inner
                .write(|b| {
                    payloads[i].extend(b);
                    Ok::<_, ()>(())
                })
                .unwrap(),
            _ => {}
        }
        tags |= match arg {
            Argument::Unsigned(_) => 1,
            Argument::Text(_) => 2,
            Argument::Owned(_) => 3,
            Argument::Nested(_) => 4,
            _ => panic!(),
        } << (i * 4);
        match arg {
            Argument::Unsigned(n) => numbers[i] = *n,
            Argument::Text(s) => strings[i] = s.to_string(),
            Argument::Owned(s) => strings[i] = s.clone(),
            Argument::Nested(inner) => {
                assert_eq!(inner.code, "E0926");
                strings[i] = refusal::frame_messages().0.to_string();
            }
            _ => panic!("unexpected argument"),
        }
    }
    let mut w = exact_game_data::Writer::new();
    w.u32(err.0.data.code[1..].parse().unwrap());
    let mut declaration = w.as_bytes().to_vec();
    declaration.extend(tags.to_le_bytes());
    declaration.extend(name.as_bytes());
    vector("declaration", &declaration);
    for n in numbers {
        w.u64(n);
    }
    for t in strings {
        w.str(&t);
    }
    w.raw(err.0.to_string().as_bytes());
    vector("refusal", w.as_bytes());
    let mut w = exact_game_data::Writer::new();
    for n in numbers {
        w.u64(n);
    }
    w.str(name);
    for payload in payloads {
        w.u32(payload.len() as u32);
        w.raw(&payload);
    }
    err.0
        .data
        .write(|b| {
            w.raw(b);
            Ok::<_, ()>(())
        })
        .unwrap();
    vector("receipt", w.as_bytes());
}
fn errors() {
    cause_rows();
    declarations();
    for (i, e) in integers().into_iter().enumerate() {
        let f = cause::int(e);
        words("cause", &[i as u64, f.data.code[1..].parse().unwrap()]);
    }
}
fn nested_errors() {
    use exact_game_core::{Entity, LinkRule, LoadError, Player, Refused, Tick};
    use exact_game_data::DecodeError;
    let dead = Entity {
        index: 3,
        generation: 1,
    };
    for (tag, e) in [
        (1, LoadError::NotASave),
        (2, LoadError::Version { saved: 2 }),
        (4, LoadError::UnknownComponent { id: 0xab }),
        (
            16,
            LoadError::Links {
                entity: dead,
                rule: LinkRule::Dead(dead),
            },
        ),
    ] {
        words(
            "nested",
            &[0, tag, cause::load(e).data.code[1..].parse().unwrap()],
        );
    }
    for (tag, e) in [
        (
            1,
            Refused::PressLimit {
                player: Player(1),
                action: "jump".into(),
            },
        ),
        (
            2,
            Refused::InputBeforeNow {
                at: Tick(1),
                now: Tick(4),
            },
        ),
        (4, Refused::RestoreOtherHistory),
        (5, Refused::RestoreOtherRecording),
        (7, Refused::DeliveryOtherHistory),
        (8, Refused::Arguments(DecodeError::End { at: 1 })),
    ] {
        words(
            "nested",
            &[1, tag, cause::refused(e).data.code[1..].parse().unwrap()],
        );
    }
    for (tag, b) in [vec![b'a', 0xff], vec![b'a', 0xc3]].into_iter().enumerate() {
        let e = std::str::from_utf8(&b).unwrap_err();
        words(
            "nested",
            &[
                2,
                tag as u64,
                cause::utf8(e).data.code[1..].parse().unwrap(),
            ],
        );
    }
}

fn cause_rows() {
    use exact_game_core::{Entity, LinkRule, LoadError, Player, Refused, SimError, Tick};
    use exact_game_data::{refusal::Argument, DecodeError};
    // Each field carries its one-based position. Five is the core save version.
    fn row(family: u64, kind: usize, saved: bool, f: Fragment) {
        let mut slots = 0;
        let mut child = 0;
        for (i, a) in f.data.arguments.iter().enumerate() {
            let value = match a {
                Argument::Unsigned(n) => *n,
                Argument::Text(t) => t.parse().unwrap(),
                Argument::Owned(t) => t.parse().unwrap(),
                Argument::Nested(n) => {
                    child = n.code[1..].parse().unwrap();
                    6
                }
                _ => panic!(),
            };
            slots |= value << (i * 4);
        }
        words(
            "descriptor",
            &[
                family,
                kind as u64,
                saved as u64,
                f.data.code[1..].parse().unwrap(),
                slots,
                child,
            ],
        );
    }
    for (k, d) in [
        DecodeError::End { at: 1 },
        DecodeError::Invalid { at: 1, what: "2" },
        DecodeError::UnknownField { ty: 1, tag: 2 },
        DecodeError::MissingField { ty: 1, tag: 2 },
        DecodeError::UnknownVariant { ty: 1, tag: 2 },
        DecodeError::TooLong {
            capacity: 1,
            len: 2,
        },
        DecodeError::Reshaped { ty: 1 },
    ]
    .into_iter()
    .enumerate()
    {
        row(0, k, false, cause::decode(d));
    }
    for (k, e) in [
        SimError::InitialContent(refusal::frame_messages().0),
        SimError::DuplicateId {
            name: "1",
            other: "2",
        },
        SimError::DuplicateList { name: "1" },
        SimError::DerivedReadsNothing { name: "1" },
        SimError::DerivedReadsUnknown { name: "1", id: 2 },
        SimError::Shape { what: "1" },
        SimError::Pause {
            field: "1",
            why: "2",
        },
        SimError::DuplicateCapability {
            name: "1",
            first: 2,
            second: 3,
        },
        SimError::Content { id: 1, why: "2" },
    ]
    .into_iter()
    .enumerate()
    {
        row(1, k, false, cause::sim(e));
    }
    let entity = Entity {
        index: 1,
        generation: 2,
    };
    for (k, rule) in [
        LinkRule::Dead(entity),
        LinkRule::NotReciprocal,
        LinkRule::NotAnEnd,
        LinkRule::NotInItsParentsList,
        LinkRule::Cycle,
    ]
    .into_iter()
    .enumerate()
    {
        row(2, k, false, cause::load(LoadError::Links { entity, rule }));
    }
    for (k, e) in [
        LoadError::Content(refusal::frame_messages().0),
        LoadError::NotASave,
        LoadError::Version { saved: 1 },
        LoadError::Chance {
            saved: 1,
            current: 2,
        },
        LoadError::UnknownComponent { id: 1 },
        LoadError::UnknownResource { id: 1 },
        LoadError::DuplicateResource { id: 1 },
        LoadError::ContentSection { id: 1 },
        LoadError::UnknownCapability { name: "1".into() },
        LoadError::DuplicateCapability { name: "1".into() },
        LoadError::UnknownStorage { id: 1, storage: 2 },
        LoadError::ResourceClass {
            id: 1,
            name: "2",
            saved_content: false,
        },
        LoadError::Mismatch {
            what: "1",
            saved: 2,
            current: 3,
        },
        LoadError::ContentMismatch {
            id: 1,
            name: "2",
            saved: 3,
            current: 4,
        },
        LoadError::Registration(SimError::Shape { what: "1" }),
        LoadError::Decode(DecodeError::End { at: 1 }),
        LoadError::Links {
            entity,
            rule: LinkRule::Cycle,
        },
    ]
    .into_iter()
    .enumerate()
    {
        row(3, k, false, cause::load(e));
    }
    row(
        3,
        11,
        true,
        cause::load(LoadError::ResourceClass {
            id: 1,
            name: "2",
            saved_content: true,
        }),
    );
    for (k, e) in [
        Refused::Content(refusal::frame_messages().0),
        Refused::PressLimit {
            player: Player(1),
            action: "2".into(),
        },
        Refused::InputBeforeNow {
            at: Tick(1),
            now: Tick(2),
        },
        Refused::RestoreConfirmed {
            checkpoint: Tick(1),
            confirmed: Tick(2),
        },
        Refused::RestoreOtherHistory,
        Refused::RestoreOtherRecording,
        Refused::ConfirmAhead {
            through: Tick(1),
            now: Tick(2),
        },
        Refused::DeliveryOtherHistory,
        Refused::Arguments(DecodeError::End { at: 1 }),
    ]
    .into_iter()
    .enumerate()
    {
        row(4, k, false, cause::refused(e));
    }
}
