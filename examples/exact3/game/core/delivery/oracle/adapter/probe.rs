// A separate binary exercises runtime public calls even when the game
// fixtures use only const declarations or never request a typed payload.
use exact_game_core::{data, Cue, CueKey, CueKind, Data, Message, Tick};
use std::fmt::Debug;
use std::hint::black_box;

type O4<T> = Option<Option<Option<Option<T>>>>;
type O16<T> = O4<O4<O4<O4<T>>>>;
type O64<T> = O16<O16<O16<O16<T>>>>;
type O65<T> = Option<O64<T>>;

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
    const NAME: CueKind = CueKind::named("鐘\0🎵");
    assert_eq!(CueKind::named(black_box(NAME.name)), NAME);
    println!("matched runtime name");
    // Standalone leaves use the published graph. Array elements exercise
    // the open decoder's field path independently.
    compare::<bool>(&[1]);
    compare::<String>(&[1, 0, 0, 0, 65]);
    compare::<[String; 1]>(&[1, 0, 0, 0, 65]);
    compare::<[u8; 1]>(&[1]);
    compare::<[u16; 1]>(&[1; 2]);
    compare::<[u32; 1]>(&[1; 4]);
    compare::<[u64; 1]>(&[1; 8]);
    compare::<[i8; 1]>(&[1]);
    compare::<[i16; 1]>(&[1; 2]);
    compare::<[i32; 1]>(&[1; 4]);
    compare::<[i64; 1]>(&[1; 8]);
    compare::<[f32; 1]>(&[1; 4]);
    compare::<[f64; 1]>(&[1; 8]);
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
    fields();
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

// A caller-defined field order, including a recovery after an invalid bool.
// Generic value() is defined in terms of decode alone.
#[derive(Debug, PartialEq)]
struct Custom(u8, i32, Vec<u8>, String);

impl Data for Custom {
    fn encode(&self, _: &mut data::Writer) {
        unreachable!()
    }
    fn shape() -> data::Shape {
        panic!("decode does not require a declaration")
    }
    fn decode(r: &mut data::Reader) -> Result<Self, data::DecodeError> {
        let n = r.len()?;
        let tag = r.take(n)?.first().copied().unwrap_or_default();
        let mut child = r.section()?;
        let _ = child.bool();
        let v = child.i32()?;
        child.finish()?;
        let body = r.bytes()?.to_vec();
        let name = r.str()?.to_owned();
        Ok(Self(tag, v, body, name))
    }
}

fn fields() {
    // Compare wire values before any floating-point operation can change a NaN.
    macro_rules! bits {
        ($ty:ty, $values:expr) => {
            for value in $values {
                let payload = value.to_le_bytes().to_vec();
                let want = data::decode::<$ty>(&payload).map(<$ty>::to_bits);
                let msg = Message {
                    tick: Tick(0),
                    topic: String::new(),
                    payload: payload.clone(),
                };
                let cue = Cue {
                    key: CueKey {
                        tick: Tick(0),
                        kind: 0,
                        source: None,
                        n: 0,
                    },
                    payload,
                };
                assert_eq!(msg.value::<$ty>().map(<$ty>::to_bits), want);
                assert_eq!(cue.value::<$ty>().map(<$ty>::to_bits), want);
                println!("matched message and cue");
            }
        };
    }
    bits!(
        f32,
        [
            0u32,
            1,
            1 << 31,
            0x7f800000,
            0xff800000,
            0x7fc01234,
            0xff800001
        ]
    );
    bits!(
        f64,
        [
            0u64,
            1,
            1 << 63,
            0x7ff0000000000000,
            0xfff0000000000000,
            0x7ff8000000001234,
            0xfff0000000000001
        ]
    );
    compare::<u8>(&[235]);
    compare::<u16>(&[4, 5]);
    compare::<u32>(&[0xff; 4]);
    compare::<i8>(&[0xff]);
    compare::<i16>(&[0x80; 2]);
    compare::<i32>(&[0x81; 4]);
    compare::<i64>(&[0x82; 8]);
    compare::<f32>(&(-0.125f32).to_le_bytes());
    compare::<f64>(&(-0.5f64).to_le_bytes());
    compare::<data::Str<2>>(&[2, 0, 0, 0, 0xc3, 0xa9]);
    compare::<data::Str<0>>(&[1, 0, 0, 0, 255]);
    compare::<data::Seq<(), 0>>(&[0, 0, 0, 0]);
    let payload = [
        1, 0, 0, 0, 42, 5, 0, 0, 0, 2, 255, 255, 255, 255, 2, 0, 0, 0, 8, 9, 1, 0, 0, 0, b'a', 7,
    ];
    for n in 0..=payload.len() {
        compare::<Custom>(&payload[..n]);
        // A nested caller still exercises the open Reader path.
        compare::<[Custom; 1]>(&payload[..n]);
    }
    // Grow beyond inline storage and page boundaries. A malformed name
    // after the large body must still refuse the whole operation.
    let mut big = data::Writer::new();
    big.bytes(&[]);
    big.section(|child| {
        child.u8(255);
        child.i32(i32::MIN);
    });
    big.bytes(&vec![0xab; (1 << 20) + 1]);
    big.str("水");
    compare::<Custom>(big.as_bytes());
    let mut bad = big.into_bytes();
    *bad.last_mut().unwrap() = 255;
    compare::<Custom>(&bad);
}
