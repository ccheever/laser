// Extra smoke probe for the scratch example only. No test sources change.
#[doc(hidden)]
pub fn gc_delivery_entries() {
    use crate::chance::RollKey;
    use crate::outbox::*;
    use exact_game_store::Entity;
    let entity = Entity {
        index: 7,
        generation: 9,
    };
    assert_eq!(entity.words(), [1, (9 << 32) | 7]);
    assert_eq!(4u64.words(), [2, 4]);
    assert_eq!("growth".words(), [3, data::fnv1a(b"growth")]);
    assert_eq!(
        chance::draw(1, 0, 0, [2, 0], 0, false, false, false, "growth"),
        1293872004330071347
    );
    assert_eq!(save::lz::MIN_BYTES, 512);
    let bytes = vec![42; (1 << 20) + 1];
    let packed = save::lz::compress(&bytes).unwrap();
    assert_eq!(save::lz::decompress(&packed).unwrap(), bytes);
    assert_eq!(
        save::lz::decompress(&[0, 0, 0, 16]),
        Err(data::DecodeError::Invalid {
            at: 4,
            what: "valid compact save section"
        })
    );
    assert_eq!(Delivery::new(&sim::probe_lifetime()).through, 0);
    let mut box1 = Outbox::default();
    let msg = Message {
        tick: Tick(2),
        topic: "a".into(),
        payload: vec![23],
    };
    box1.message(msg.clone());
    let key = box1.cue(
        (Tick(2), 33, Some(entity)),
        vec![1],
        ((false, false), &mut 0),
    );
    let cue = Cue {
        key,
        payload: vec![1],
    };
    assert_eq!(box1.messages(), [msg.clone()]);
    assert_eq!(box1.cues(), [cue.clone()]);
    let mut box2 = box1.clone();
    assert_eq!(box1, box2);
    box2.discard(3);
    assert_ne!(box1, box2);
    box2.open(
        &data::encode(&vec![msg.clone()]),
        &data::encode(&vec![cue.clone()]),
        box1.digest,
    )
    .unwrap();
    assert_eq!(box1, box2);
    let (_, order) = box2.order(3, 0, Policy::Live);
    assert_eq!(order, [0, 1u64 << 32]);
    assert_eq!(box2.take(3), (vec![msg], vec![cue]));
}
