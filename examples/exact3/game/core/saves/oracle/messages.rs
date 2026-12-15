use exact_game_core::{
    data::DecodeError, Entity, Game, Identity, Input, LinkRule, LoadError, Registration, Sim, World,
};
use LoadError::*;

struct Invalid<const CHAIN: bool>;
impl<const CHAIN: bool> Game for Invalid<CHAIN> {
    type Args = ();
    fn registration() -> Registration {
        let a = Identity {
            logic: 1,
            content: 2,
        };
        let b = Identity {
            logic: 3,
            content: 4,
        };
        let c = Identity {
            logic: 5,
            content: 6,
        };
        if CHAIN {
            Registration::new().continues_chain(c, vec![(a, b, vec![])])
        } else {
            Registration::new()
                .continues(c, a, vec![])
                .continues(b, a, vec![])
        }
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn main() {
    let name = "trial";
    let x = u64::MAX;
    let entity = Entity {
        index: 2,
        generation: 3,
    };
    let rule = LinkRule::Cycle;
    let link = format!("{entity}: {rule}");
    let cases: [(u32, u64, u64, &str, LoadError); 23] = [
        (1, 0, 0, "", NotASave),
        (2, u32::MAX.into(), 0, "", Version { saved: u32::MAX }),
        (3, x, 0, "", Decode(DecodeError::End { at: usize::MAX })),
        (
            4,
            1 << 32,
            0,
            "UTF-8",
            Decode(DecodeError::Invalid {
                at: 1 << 32,
                what: "UTF-8",
            }),
        ),
        (
            14,
            u32::MAX.into(),
            u32::MAX.into(),
            "rate",
            Mismatch {
                what: "rate",
                saved: u32::MAX,
                current: u32::MAX,
            },
        ),
        (
            17,
            x,
            u32::MAX.into(),
            "",
            Decode(DecodeError::UnknownVariant {
                ty: x,
                tag: u32::MAX,
            }),
        ),
        (2, 7, 0, "", Version { saved: 7 }),
        (3, 23, 0, "", Decode(DecodeError::End { at: 23 })),
        (
            4,
            0,
            0,
            "UTF-8",
            Decode(DecodeError::Invalid {
                at: 0,
                what: "UTF-8",
            }),
        ),
        (
            5,
            x,
            0,
            "",
            Chance {
                saved: x,
                current: 0,
            },
        ),
        (
            6,
            x,
            255,
            "",
            UnknownStorage {
                id: x,
                storage: 255,
            },
        ),
        (7, x, 0, "", DuplicateResource { id: x }),
        (8, x, 0, "", ContentSection { id: x }),
        (9, 0, 0, name, DuplicateCapability { name: name.into() }),
        (10, x, 0, "", UnknownComponent { id: x }),
        (11, x, 0, "", UnknownResource { id: x }),
        (12, 0, 0, name, UnknownCapability { name: name.into() }),
        (
            13,
            0,
            0,
            name,
            ResourceClass {
                id: x,
                name,
                saved_content: false,
            },
        ),
        (
            13,
            1,
            0,
            name,
            ResourceClass {
                id: x,
                name,
                saved_content: true,
            },
        ),
        (
            14,
            0,
            30,
            "tick rate",
            Mismatch {
                what: "tick rate",
                saved: 0,
                current: 30,
            },
        ),
        (
            15,
            x,
            1,
            name,
            ContentMismatch {
                id: x,
                name,
                saved: x,
                current: 1,
            },
        ),
        (16, 0, 0, &link, Links { entity, rule }),
        (
            17,
            x,
            77,
            "",
            Decode(DecodeError::UnknownVariant { ty: x, tag: 77 }),
        ),
    ];
    for (code, a, b, text, error) in cases {
        println!("{code}\t{a}\t{b}\t{text}\t{error}");
    }
    let id = Identity {
        logic: 5,
        content: 6,
    };
    let direct = Sim::new::<Invalid<false>>((), 0, id).err().unwrap();
    let chain = Sim::new::<Invalid<true>>((), 0, id).err().unwrap();
    println!("138\t0\t0\t1,2,3,4,5,6\t{direct}");
    println!("139\t0\t0\t1,2,5,6\t{chain}");
}
