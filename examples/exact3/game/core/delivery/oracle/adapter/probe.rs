// A separate binary exercises runtime public calls even when the game
// fixtures use only const declarations or never request a typed payload.
use exact_game_core::{data, Cue, CueKey, CueKind, Data, Message, Tick};
use std::fmt::Debug;
use std::hint::black_box;

include!("probe/deep.rs");

fn compare<T: Data + Debug + PartialEq>(payload: &[u8]) {
    let want = data::decode::<T>(payload);
    let msg = Message {
        tick: Tick(5),
        topic: "t".into(),
        payload: payload.into(),
    };
    let cue = Cue {
        key: CueKey {
            tick: msg.tick,
            kind: 7,
            source: None,
            n: 1,
        },
        payload: payload.into(),
    };
    assert_eq!(msg.value::<T>(), want);
    assert_eq!(cue.value::<T>(), want);
    println!("matched message and cue");
}

fn main() {
    exact_game_core::gc_delivery_entries();
    const NAME: CueKind = CueKind::named("鐘\0🎵");
    assert_eq!(CueKind::named(black_box(NAME.name)), NAME);
    println!("matched runtime name");
    compare::<[bool; 3]>(&[2]);
    compare::<Vec<u8>>(&[2, 0, 0, 0, 1]);
    compare::<Vec<u32>>(&[1, 0, 0, 0, 42]);
    compare::<Vec<[bool; 2]>>(&[1, 0, 0, 0, 3]);
    compare::<Option<Vec<bool>>>(&[1, 2, 0, 0, 0, 1, 0]);
    compare::<String>(&[1, 0, 0, 0, 255]);
    compare::<u64>(&u64::MAX.to_le_bytes());
    compare::<bool>(&[1, 0]);
    compare::<data::Seq<bool, 1>>(&[2, 0, 0, 0]);
    compare::<data::Seq<bool, 2>>(&[2, 0, 0, 0, 1]);
    compare::<data::Seq<(), 2>>(&[2, 0, 0, 0]);
    compare::<data::Str<1>>(&[2, 0, 0, 0, 65, 66]);
    compare::<Vec<data::Str<0>>>(&[1, 0, 0, 0, 1, 0, 0, 0, 65]);
    compare::<Vec<()>>(&[0, 0, 0, 0]);
    compare::<Vec<()>>(&[1, 0, 0, 0, 4]);
    nested_empty();
    compare::<O64<u8>>(&[0]);
    compare::<O65<u8>>(&[0]);
    compare::<O65<u8>>(&[&[1u8; 65][..], &[42]].concat());
    compare::<O65<u8>>(&[1; 65]);
    compare::<O65<u8>>(&[&[1u8; 64][..], &[2]].concat());
}

fn nested_empty() {
    compare::<Option<Vec<()>>>(&[0]);
    compare::<Option<Vec<()>>>(&[1, 0, 0, 0, 0]);
    compare::<Option<Vec<()>>>(&[1, 1, 0, 0, 0, 7]);
    compare::<Vec<[u8; 0]>>(&[0, 0, 0, 0]);
    compare::<Vec<[u8; 0]>>(&[1, 0, 0, 0, 7]);
    compare::<Vec<Option<Vec<()>>>>(&[2, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
}
