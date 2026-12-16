// One executable source, linked once to stock Core and once to the
// integrated Data adapter. Include conversion, allocation and drop.
use exact_game_core::{data, Cue, CueKey, Entity, Message, Tick};
use std::hint::black_box;

fn run() -> u64 {
    let mut digest = 0u64;
    for i in 0..8192u32 {
        let tick = Tick(i.into());
        let key = CueKey {
            tick,
            kind: 13,
            source: (i % 2 == 0).then_some(Entity {
                index: i,
                generation: 5,
            }),
            n: i % 8,
        };
        let message = Message {
            tick,
            topic: "test/水".into(),
            payload: i.to_le_bytes().to_vec(),
        };
        let cue = Cue {
            key,
            payload: vec![i as u8; (i % 32) as usize],
        };
        let m = data::encode(black_box(&message));
        let c = data::encode(black_box(&cue));
        let got = data::decode::<Message>(black_box(&m)).unwrap();
        assert_eq!(got, message);
        assert_eq!(got.value::<u32>().unwrap(), i);
        assert_eq!(data::decode::<Cue>(black_box(&c)).unwrap(), cue);
        digest = digest.rotate_left(7) ^ data::fnv1a(&m) ^ data::fnv1a(&c);
    }
    digest
}

fn main() {
    let expected = run();
    let start = std::time::Instant::now();
    assert_eq!(black_box(run()), expected);
    println!("{} {expected}", start.elapsed().as_nanos());
}
