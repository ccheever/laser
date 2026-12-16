// Extra smoke probe for the scratch example only. No test sources change.
#[doc(hidden)]
pub fn gc_delivery_entries() {
    use crate::chance::RollKey;
    use crate::outbox::*;
    use exact_game_store::Entity;
    fn declaration<T: Data>(name: &str, size: usize) {
        let data::Shape::Record(record) = T::shape() else {
            panic!()
        };
        assert_eq!(record.name, name);
        assert_eq!(record.id, data::fnv1a(name.as_bytes()));
        let bytes = [0; 40];
        let mut reader = data::Reader::new(&bytes);
        T::skip(&mut reader).unwrap();
        assert_eq!(reader.position(), size);
    }
    declaration::<Message>("Message", 16);
    declaration::<CueKey>("CueKey", 21);
    declaration::<Cue>("Cue", 25);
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
    // Compare both forms of the K interface against the original Data bytes.
    let mut m = [0; 64];
    let mut c = [0; 64];
    let mut rows = [0; 1];
    let mut slots = [0; 16];
    let initial = gc::gc_outbox_new().unwrap();
    let state = gc::gc_outbox_message(&initial, &mut m, &mut rows, 2, b"a", &[23]).unwrap();
    let state = gc::gc_outbox_cue(
        &state,
        &mut c,
        &mut rows,
        &mut slots,
        2,
        33,
        true,
        7,
        9,
        &[1],
        true,
        false,
        false,
    )
    .unwrap();
    assert_eq!(state.status, 0);
    assert_eq!(state.digest, box1.digest());
    assert_eq!(&m[..state.message_end as usize], data::encode(&msg));
    assert_eq!(&c[..state.cue_end as usize], data::encode(&cue));
    assert_eq!(
        data::decode::<Message>(&m[..state.message_end as usize]),
        Ok(msg.clone())
    );
    assert_eq!(
        data::decode::<Cue>(&c[..state.cue_end as usize]),
        Ok(cue.clone())
    );
    assert_eq!(data::decode::<CueKey>(&c[..29]), Ok(key));
    assert_eq!(data::encode(&key), &c[..29]);
    // Compare portable take and discard with the detached owner.
    let cut = gc::gc_outbox_confirmed(&state, &m, &c, &rows, &rows, 3, false).unwrap();
    assert_eq!((cut.messages, cut.cues), (1, 1));
    let mut pm = vec![0; cut.message_bytes as usize + 4];
    let mut pc = vec![0; cut.cue_bytes as usize + 4];
    let left = gc::gc_outbox_take(
        &state,
        &mut m.clone(),
        &mut c.clone(),
        &mut rows.clone(),
        &mut rows.clone(),
        3,
        &mut pm,
        &mut pc,
    )
    .unwrap();
    assert_eq!(
        (left.status, left.digest, left.messages, left.cues),
        (0, state.digest, 0, 0)
    );
    assert_eq!(box1.checkpoint(), (pm, pc, state.digest));
    let dropped =
        gc::gc_outbox_discard(&state, &mut m, &mut c, &mut rows.clone(), &mut rows, 3).unwrap();
    assert_eq!(
        (dropped.digest, dropped.messages, dropped.cues),
        (state.digest, 0, 0)
    );
    let mut box2 = box1.clone();
    let fork_id = box2.probe_history();
    assert_ne!(fork_id, box1.probe_history());
    assert_eq!(box1, box2);
    box2.discard(3);
    assert_ne!(box1, box2);
    box2.open(
        &data::encode(&vec![msg.clone()]),
        &data::encode(&vec![cue.clone()]),
        box1.digest(),
    )
    .unwrap();
    assert_eq!(box1, box2);
    assert_eq!(box2.probe_history(), fork_id);
    let (_, order) = box2.order(3, 0, Policy::Live);
    assert_eq!(order, [0, 1u64 << 32]);
    assert_eq!(box2.take(3), (vec![msg], vec![cue]));
    assert_eq!(box2.digest(), dropped.digest);
    assert_eq!(box2.checkpoint(), (vec![0; 4], vec![0; 4], dropped.digest));
    assert!(box2.open(&[0; 4], &[1; 4], 77).is_err());
    assert_eq!(box2.checkpoint(), (vec![0; 4], vec![0; 4], dropped.digest));
    box2.clone_from(&box1);
    assert_eq!(box2.probe_history(), fork_id);
    assert_eq!(box2, box1);
    box2.discard(3);
    assert_ne!(box2, box1);
    // Recycle a populated session while a distinct fork is still live.
    let old_id = box1.probe_history();
    drop(box1);
    let mut clean = Outbox::default();
    assert_ne!(clean.probe_history(), old_id);
    assert_ne!(clean.probe_history(), fork_id);
    assert_eq!(clean.checkpoint(), (vec![0; 4], vec![0; 4], initial.digest));
    let first = clean.cue(
        (Tick(2), 33, Some(entity)),
        vec![],
        ((false, false), &mut 0),
    );
    assert_eq!(first.n, 0);
    assert_eq!(box2.digest(), dropped.digest);
}
