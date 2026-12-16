
// Rust's answers for systematic edits of pending checkpoints, appended to a
// disposable copy of input.rs to reach Pending. Each base is truncated at
// every length, extended by one byte and has every byte replaced by a few
// values. Each case records Pending::read, then write, hash_encode and
// validate of what was read. Limit cases around 256 names per player are
// recorded whole. Lines are "PC name hex"; pending_corpus.py turns them
// into K tables and the check requires them to equal the committed file.
#[cfg(test)]
mod pending_corpus {
    use super::*;
    use crate::data::Named;

    const BAD: u32 = u32::MAX;

    fn word(t: &mut Vec<u8>, v: u32) {
        t.extend_from_slice(&v.to_le_bytes());
    }

    fn blob(t: &mut Vec<u8>, b: &[u8]) {
        word(t, b.len() as u32);
        t.extend_from_slice(b);
    }

    fn refusal(e: &DecodeError) -> (u32, u32) {
        let id = |name: &str| crate::data::fnv1a(name.as_bytes());
        match *e {
            DecodeError::End { at } => (1, at as u32),
            DecodeError::Invalid { at, what } => (
                match what {
                    "a length within the bytes" | "a count within the bytes" => 2,
                    "UTF-8" => 3,
                    "a bool" => 4,
                    "the end of the value" => 8,
                    "held contact slots must be unique, ordered and down" => 10,
                    other => panic!("{other}"),
                },
                at as u32,
            ),
            DecodeError::UnknownVariant { ty, .. } => {
                #[cfg(exact_game_two_contacts)]
                if ty == id(<ContactSlot as Named>::NAME) {
                    return (5, BAD);
                }
                if ty == id(<PointerPhase as Named>::NAME) {
                    (6, BAD)
                } else if ty == id(<InputKind as Named>::NAME) {
                    (7, BAD)
                } else {
                    panic!("{e:?}")
                }
            }
            _ => panic!("{e:?}"),
        }
    }

    fn code(e: DecodeError) -> u32 {
        let DecodeError::Invalid { at: 0, what } = e else { panic!("{e:?}") };
        match what.split_whitespace().next().unwrap() {
            "pending" => 11,
            "at" => 12,
            "held" => 13,
            "press" => 14,
            "duplicate" => 15,
            _ => panic!("{what}"),
        }
    }

    /// One row: src, version, slots, now, then Rust's status, offset,
    /// canonical bytes, hash bytes and validation code. A canonical form
    /// equal to src and a hash that is a prefix of src are stored as flags.
    fn case(t: &mut Vec<u8>, src: &[u8], version: u32, now: u64) {
        blob(t, src);
        word(t, version);
        t.push(u8::from(cfg!(exact_game_two_contacts)));
        t.extend_from_slice(&now.to_le_bytes());
        match Pending::read(src, version) {
            Ok((p, moves, anchors)) => {
                let mut canon = Writer::new();
                p.write(&moves, &anchors, &mut canon);
                let mut hash = Writer::new();
                p.hash_encode(&mut hash);
                word(t, 0);
                word(t, 0);
                let (canon, hash) = (canon.as_bytes(), hash.as_bytes());
                if canon == src {
                    t.push(0);
                } else {
                    t.push(1);
                    blob(t, canon);
                }
                if src.starts_with(hash) {
                    t.push(0);
                    word(t, hash.len() as u32);
                } else {
                    t.push(1);
                    blob(t, hash);
                }
                word(t, p.validate(Tick(now), &moves, &anchors.primary).map_or_else(code, |()| 0));
            }
            Err(e) => {
                let (status, at) = refusal(&e);
                word(t, status);
                word(t, at);
            }
        }
    }

    fn edits(base: &[u8]) -> Vec<Vec<u8>> {
        let mut out = vec![];
        for n in 0..base.len() {
            out.push(base[..n].to_vec());
        }
        let mut longer = base.to_vec();
        longer.push(0);
        out.push(longer);
        for i in 0..base.len() {
            for v in [0u8, 1, 2, 0x80, 0xff] {
                if base[i] != v {
                    let mut b = base.to_vec();
                    b[i] = v;
                    out.push(b);
                }
            }
        }
        out
    }

    fn emit(name: &str, t: &[u8]) {
        let hex: String = t.iter().map(|b| format!("{b:02x}")).collect();
        println!("PC {name} {hex}");
    }

    fn pointer(view: u32, phase: PointerPhase) -> Pointer {
        Pointer { position: [-3, 4], view_size: [5, 6], view, phase, ray: None }
    }

    fn event(at: u64, player: u8, kind: InputKind) -> InputEvent {
        InputEvent { at: Tick(at), player: Player(player), kind }
    }

    fn save(p: &Pending, moves: &Vec<InputEvent>, anchors: &[u8]) -> Vec<u8> {
        let mut w = Writer::new();
        p.encode(&mut w);
        moves.encode(&mut w);
        w.raw(anchors);
        w.as_bytes().to_vec()
    }

    fn anchors(primary: &[ContactAnchor]) -> Vec<u8> {
        let mut w = Writer::new();
        primary.to_vec().encode(&mut w);
        w.as_bytes().to_vec()
    }

    fn named(player: u8, n: u32) -> Vec<Press> {
        (0..n).map(|i| Press(Player(player), format!("p{player}n{i}"), Tick(0))).collect()
    }

    fn pressed(at: u64, player: u8, name: &str) -> InputEvent {
        event(at, player, InputKind::Pressed(name.into()))
    }

    #[test]
    fn pending_corpus() {
        let nan = f32::from_bits(0x7fc0_0001);
        let quiet = f32::from_bits(0xff80_0001);
        let axis = |at, name: &str| event(at, 1, InputKind::Axis(name.into(), [quiet, 1.0]));
        let mut bases: Vec<(&str, u32, u64, Vec<u8>)> = vec![];
        // Held actions and axes, queued axis and content, one buffered press.
        let held = Pending {
            held: vec![Held {
                player: Player(2),
                actions: vec!["a".into()],
                axes: vec![Axis { name: "x".into(), value: [nan, -0.0] }, Axis { name: "y".into(), value: [0.5, quiet] }],
            }],
            queue: vec![axis(4, "y"), event(5, 0, InputKind::Content { resource: 1, digest: u64::MAX })],
            presses: vec![Press(Player(0), "c".into(), Tick(1))],
            contacts: vec![],
        };
        let mut src = Writer::new();
        held.encode(&mut src);
        bases.push(("held", 5, 4, src.as_bytes().to_vec()));
        // Three held contacts with anchors after one held move.
        let contacts = Pending {
            held: vec![],
            queue: vec![pressed(5, 0, "b")],
            presses: vec![],
            contacts: vec![ContactState(Player(1), 9, true), ContactState(Player(3), 1, false), ContactState(Player(3), 2, true)],
        };
        let moves = vec![event(7, 1, InputKind::Pointer(pointer(9, PointerPhase::Move)))];
        let three = anchors(&[ContactAnchor(Player(1), 9, [5, 6]), ContactAnchor(Player(3), 1, [0, 0]), ContactAnchor(Player(3), 2, [1, 1])]);
        bases.push(("anchors", 5, 5, save(&contacts, &moves, &three)));
        // A legacy checkpoint with held moves, whose axes shift by the
        // presses and contacts the current form inserts.
        let mut legacy = Writer::new();
        vec![Held { player: Player(0), actions: vec!["a".into()], axes: vec![] }].encode(&mut legacy);
        vec![axis(2, "z")].encode(&mut legacy);
        vec![axis(3, "w")].encode(&mut legacy);
        bases.push(("legacy", 3, 0, legacy.as_bytes().to_vec()));
        // Idle pending input with one held axis move and no anchors.
        bases.push(("moves", 5, 0, save(&Pending::default(), &vec![axis(1, "m")], &[])));
        #[cfg(exact_game_two_contacts)]
        {
            // A queued contact and a held contact slot after the empty primary list.
            let queued = Pending {
                held: vec![],
                queue: vec![
                    event(4, 1, InputKind::Contact(ContactSlot::Second, pointer(9, PointerPhase::Down))),
                    pressed(4, 1, "a"),
                ],
                presses: vec![],
                contacts: vec![ContactState(Player(1), 9, true)],
            };
            let mut slots = Writer::new();
            Vec::<ContactAnchor>::new().encode(&mut slots);
            slots.len(1);
            Player(1).encode(&mut slots);
            ContactSlot::Second.encode(&mut slots);
            pointer(9, PointerPhase::Down).encode(&mut slots);
            [1i32, 2].encode(&mut slots);
            slots.bool(true);
            let moves = vec![event(6, 1, InputKind::Contact(ContactSlot::First, pointer(9, PointerPhase::Move)))];
            bases.push(("slots", 5, 4, save(&queued, &moves, slots.as_bytes())));
        }
        let suffix = if cfg!(exact_game_two_contacts) { "_slots" } else { "" };
        for (name, version, now, base) in &bases {
            let mut t = vec![];
            for src in edits(base) {
                case(&mut t, &src, *version, *now);
            }
            emit(&format!("{name}{suffix}"), &t);
        }
        // Whole limit cases: 256 distinct names per player, with duplicates
        // across presses and queue, other players, releases and player 255.
        let mut t = vec![];
        let mut limit = |presses: Vec<Press>, queue: Vec<InputEvent>| {
            let p = Pending { held: vec![], queue, presses, contacts: vec![] };
            let mut w = Writer::new();
            p.encode(&mut w);
            case(&mut t, w.as_bytes(), 5, 0);
        };
        limit(named(0, 256), vec![pressed(1, 0, "p0n3")]);
        limit(named(0, 256), vec![pressed(1, 0, "new")]);
        limit([named(0, 256), named(1, 1)].concat(), vec![]);
        limit([named(1, 1), named(0, 256)].concat(), vec![pressed(1, 1, "p1n0")]);
        limit([named(0, 1), named(1, 256)].concat(), vec![]);
        limit([named(0, 1), named(1, 257)].concat(), vec![]);
        limit(named(0, 255), vec![event(1, 0, InputKind::Released("new".into())), pressed(1, 1, "new"), pressed(2, 0, "p0n9")]);
        limit(named(0, 255), vec![pressed(1, 0, "new"), pressed(2, 0, "new"), pressed(3, 0, "two")]);
        // Releases, axes and other players' presses are not this player's names.
        limit(named(0, 256), vec![event(1, 0, InputKind::Released("new".into()))]);
        limit(named(0, 256), vec![event(1, 0, InputKind::Axis("new".into(), [0.0, 0.0]))]);
        limit(named(0, 256), vec![pressed(1, 1, "new")]);
        limit(named(255, 256), vec![]);
        limit(named(255, 257), vec![]);
        limit(vec![], (0..257).map(|i| pressed(1, 1, &format!("q{i}"))).collect());
        limit(vec![], (0..256).map(|i| pressed(1, 1, &format!("q{i}"))).collect());
        limit(vec![], (0..257).map(|i| pressed(1, (i % 2) as u8, &format!("{}", "q".repeat(1 + i as usize % 3)))).collect());
        #[cfg(exact_game_two_contacts)]
        limit(named(1, 256), vec![
            event(1, 1, InputKind::Contact(ContactSlot::First, pointer(2, PointerPhase::Down))),
            pressed(1, 1, "late"),
        ]);
        // Primary anchors then an explicit empty slot list, which the
        // canonical form omits.
        #[cfg(exact_game_two_contacts)]
        case(&mut t, &save(&contacts, &moves, &[three.as_slice(), &[0; 4]].concat()), 5, 5);
        emit(&format!("limits{suffix}"), &t);
    }
}
