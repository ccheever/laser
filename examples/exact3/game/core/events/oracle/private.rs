// Appended to the disposable oracle as a unit test to reach private methods.
// The original read, write, hash, validation and admission paths are intact.
#[test]
fn private_event_vectors() {
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn save(input: &Input, now: u64) {
        let pending = &input.pending;
        let mut bytes = Writer::new();
        pending.write(&input.moves, &input.anchors, &mut bytes);
        let src = hex(bytes.as_bytes());
        let code = match pending.validate(Tick(now), &input.moves, &input.anchors.primary) {
            Ok(()) => 0,
            Err(DecodeError::Invalid { at: 0, what }) => {
                match what.split_whitespace().next().unwrap() {
                    "pending" => 11,
                    "at" => 12,
                    "held" => 13,
                    "press" => 14,
                    "duplicate" => 15,
                    _ => panic!("{what}"),
                }
            }
            Err(e) => panic!("{e:?}"),
        };
        println!("EV validate {src} {now} {code}");
        if bytes.as_bytes().len() > 1024 {
            return;
        }
        let mut hash = Writer::new();
        pending.hash_encode(&mut hash);
        println!("EV save {src} 5 true {}", hex(hash.as_bytes()));
        let mut extended = Writer::new();
        pending.encode(&mut extended);
        input.moves.encode(&mut extended);
        input.anchors.primary.encode(&mut extended);
        println!("EV save {} 5 false {src}", hex(extended.as_bytes()));
        let mut legacy = Writer::new();
        pending.held.encode(&mut legacy);
        pending.queue.encode(&mut legacy);
        let (p, m, a) = Pending::read(legacy.as_bytes(), 3).unwrap();
        let mut converted = Writer::new();
        p.write(&m, &a, &mut converted);
        println!(
            "EV save {} 3 false {}",
            hex(legacy.as_bytes()),
            hex(converted.as_bytes())
        );
    }
    fn sample(at: u64, player: u8, view: u32, phase: PointerPhase) -> InputEvent {
        InputEvent {
            at: Tick(at),
            player: Player(player),
            kind: InputKind::Pointer(Pointer {
                position: [-12, 8],
                view_size: [60, 40],
                view,
                phase,
                ray: None,
            }),
        }
    }
    use PointerPhase::*;
    let mut i = Input::default();
    save(&i, 0);
    i.pending.queue.push(sample(7, 3, 2, Down));
    save(&i, 7);
    save(&i, 8);
    i.pending.queue.push(sample(6, 1, 1, Down));
    save(&i, 5);
    i.pending.queue.clear();
    i.moves = vec![
        sample(7, 3, 2, Move),
        sample(7, 1, 9, Move),
        sample(7, 1, 3, Move),
    ];
    save(&i, 7);
    save(&i, 8);
    i.moves.push(sample(7, 1, 9, Down));
    save(&i, 7);
    i.moves.pop();
    i.anchors.primary.push(ContactAnchor(Player(3), 2, [5, 6]));
    save(&i, 7);
    i.pending.contacts.push(ContactState(Player(3), 2, true));
    save(&i, 7);
    i.anchors.primary.push(ContactAnchor(Player(3), 2, [5, -1]));
    save(&i, 7);
    i.anchors.primary.pop();
    i.anchors.primary.push(ContactAnchor(Player(1), 9, [0, 1]));
    i.pending
        .contacts
        .insert(0, ContactState(Player(1), 9, false));
    save(&i, 7);
    for omit in [false, true] {
        let mut src = Writer::new();
        i.moves.encode(&mut src);
        i.anchors.primary.encode(&mut src);
        src.len(0);
        let mut h = crate::data::Hasher::new();
        i.fault = omit.then_some(InputFault::HashOmitsHeldMoves);
        i.hash_moves(&mut h, &mut Writer::new());
        println!("EV digest {} {omit} {}", hex(src.as_bytes()), h.finish());
    }
    let mut i = Input::default();
    for n in 0..=256u32 {
        if n >= 255 {
            save(&i, 0);
            for (p, name) in [(0, "new"), (0, "A"), (1, "new")] {
                let mut src = Writer::new();
                i.pending.presses.encode(&mut src);
                i.pending.queue.encode(&mut src);
                let e = InputEvent {
                    at: Tick(1),
                    player: Player(p),
                    kind: InputKind::Pressed(name.into()),
                };
                let refused = i.check_press(&e).is_err();
                println!(
                    "EV limit {} {p} {} {}",
                    hex(src.as_bytes()),
                    hex(name.as_bytes()),
                    u8::from(refused)
                );
            }
        }
        let name = char::from_u32(n).unwrap().to_string();
        i.pending.presses.push(Press(Player(0), name, Tick(0)));
    }
    save(&i, 0);
    let mut ordered = Input::default();
    for tick in [3, 0, 3, 1, 3, 2, 0, u64::MAX] {
        let mut ticks = Writer::new();
        for row in &ordered.pending.queue {
            ticks.u64(row.at.0)
        }
        let e = InputEvent {
            at: Tick(tick),
            player: Player(2),
            kind: InputKind::Arguments(vec![]),
        };
        let rank = ordered.push(e);
        println!("EV insert {} {tick} {rank}", hex(ticks.as_bytes()));
    }
}
