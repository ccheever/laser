
// Seeded admissions through the recording wrapper of harvest.rs: random
// queues of every event kind, players, names and views, folded and live
// ticks, every input fault, consumption and gaps around the press window.
// Each call appends its before and after frames to EVENTS_LOG.
#[cfg(test)]
mod generated_admissions {
    use super::*;
    use crate::{Player, Tick};
    use std::rc::Rc;

    const FAULTS: [InputFault; 15] = [
        InputFault::UnsavedPressBuffer,
        InputFault::PausePlaysBacklog,
        InputFault::ArrivalOrderedPresses,
        InputFault::FoldReportsPress,
        InputFault::FoldDropsReleases,
        InputFault::FoldScansQueue,
        InputFault::PauseReencodes,
        InputFault::DuplicatePresent,
        InputFault::UnboundedPresses,
        InputFault::FoldStreamOrder,
        InputFault::FoldOwnsContacts,
        InputFault::ReverseStream,
        InputFault::HashOmitsHeldMoves,
        InputFault::AdmissionKeepsHeldMove,
        InputFault::FrontRemovedArguments,
    ];

    struct Empty;
    impl crate::Game for Empty {
        type Args = ();
        fn registration() -> crate::Registration {
            crate::Registration::new()
        }
        fn setup(_: &mut crate::World, _: &()) {}
        fn tick(_: &mut crate::World, _: &Input, _: &()) {}
    }

    fn blob(line: &mut Vec<u8>, bytes: &[u8]) {
        line.extend((bytes.len() as u32).to_le_bytes());
        line.extend(bytes);
    }

    /// Rust's holding, contact cancellations and held-move digest for this
    /// input at this tick, appended to EVENTS_SNAPSHOTS with K's inputs.
    fn snapshot(sim: &mut crate::Sim, input: &Input, tick: u64) {
        use std::{fs::OpenOptions, io::Write};
        let Ok(path) = std::env::var("EVENTS_SNAPSHOTS") else { return };
        sim.input = input.clone();
        sim.world.tick = tick;
        let mut line = Vec::new();
        line.extend(tick.to_le_bytes());
        let omit = input.fault == Some(InputFault::HashOmitsHeldMoves);
        line.push(u8::from(omit));
        line.push(u8::from(cfg!(exact_game_two_contacts)));
        blob(&mut line, &input.event_frame(false));
        blob(&mut line, &crate::data::encode(&sim.holding()));
        #[allow(unused_mut)]
        let mut w = Writer::new();
        #[cfg(exact_game_two_contacts)]
        {
            input.pending.contacts.encode(&mut w);
            input.anchors.primary.encode(&mut w);
            input.anchors.slots.encode(&mut w);
            input.pending.queue.encode(&mut w);
            input.moves.encode(&mut w);
        }
        blob(&mut line, w.as_bytes());
        #[cfg(exact_game_two_contacts)]
        blob(&mut line, &crate::data::encode(&sim.contact_cancellations()));
        #[cfg(not(exact_game_two_contacts))]
        blob(&mut line, &[]);
        let mut w = Writer::new();
        input.moves.encode(&mut w);
        input.anchors.primary.encode(&mut w);
        #[cfg(exact_game_two_contacts)]
        input.anchors.slots.encode(&mut w);
        #[cfg(not(exact_game_two_contacts))]
        w.len(0);
        blob(&mut line, w.as_bytes());
        let mut h = crate::data::Hasher::new();
        input.hash_moves(&mut h, &mut Writer::new());
        line.extend(h.finish().to_le_bytes());
        let mut file = OpenOptions::new().create(true).append(true).open(path).unwrap();
        file.write_all(&line).unwrap();
    }

    #[test]
    fn generated_admissions() {
        let mut sim = crate::Sim::new::<Empty>((), 0, crate::Identity::default()).unwrap();
        let mut seed = 0x2545_f491u32;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        let names = ["a", "b", "", "λ", "ab", "a\u{0}"];
        let views = [0u32, 0, 1, 0x8000_0000, u32::MAX];
        let phases = [PointerPhase::Down, PointerPhase::Move, PointerPhase::Up, PointerPhase::Cancel];
        let gaps = [0u64, 1, 1, 1, 2, 59, 60, 61];
        // A name pressed again while still buffered, with and without the
        // arrival-order fault.
        for fault in [None, Some(InputFault::ArrivalOrderedPresses)] {
            let mut input = Input::default();
            input.fault = fault;
            let mut queued = vec![];
            for (tick, name) in [(0u64, "b"), (1, "a"), (2, "b"), (3, "c"), (4, "a")] {
                input.push(InputEvent { at: Tick(tick), player: Player(1), kind: InputKind::Pressed(name.into()) });
                input.admit(Tick(tick), false, &mut queued);
                input.finish_tick();
            }
        }
        // Folded ticks admit streams in (player, name, kind, view) order. Rows
        // a tick appends (samples, anchors, contacts, fault 4's edges) follow
        // that order, so streams arrive here in reverse of it.
        let at = |tick, player, kind| InputEvent { at: Tick(tick), player: Player(player), kind };
        let point = |view: u32, phase| Pointer { position: [view as i32 % 7, -2], view_size: [64, 48], view, phase, ray: None };
        for fault in [None, Some(InputFault::FoldStreamOrder), Some(InputFault::ReverseStream)] {
            let mut input = Input::default();
            input.fault = fault;
            let mut queued = vec![];
            let views = [(2u8, 5u32), (1, 9), (2, 9), (0, 0x8000_0000), (0, 5), (1, 3)];
            for (tick, fold, phases) in [
                (0u64, false, [PointerPhase::Down, PointerPhase::Down]),
                (1, true, [PointerPhase::Move, PointerPhase::Move]),
                (2, true, [PointerPhase::Up, PointerPhase::Cancel]),
            ] {
                for (i, &(player, view)) in views.iter().enumerate().rev() {
                    input.push(at(tick, player, InputKind::Pointer(point(view, phases[i % 2]))));
                    #[cfg(exact_game_two_contacts)]
                    for slot in [ContactSlot::Second, ContactSlot::First] {
                        input.push(at(tick, player, InputKind::Contact(slot, point(view, phases[(i + 1) % 2]))));
                    }
                    if i % 2 == 0 {
                        input.push(at(tick, 0, InputKind::Message(Inbound { topic: "m".into(), payload: vec![i as u8] })));
                        input.push(at(tick, 1, InputKind::Content { resource: i as u64, digest: 1 }));
                    }
                }
                input.admit(Tick(tick), fold, &mut queued);
                input.finish_tick();
            }
        }
        // The same for owned contacts alone, small enough for the K corpus:
        // both slots of one view, and views whose high bit decides the order.
        #[cfg(exact_game_two_contacts)]
        for fault in [None, Some(InputFault::ReverseStream)] {
            let mut input = Input::default();
            input.fault = fault;
            let mut queued = vec![];
            let streams = [(1u8, ContactSlot::First, 9u32), (1, ContactSlot::Second, 9), (0, ContactSlot::First, 5), (0, ContactSlot::First, 0x8000_0000)];
            for (tick, fold, phase) in [(0u64, false, PointerPhase::Down), (1, true, PointerPhase::Move), (2, true, PointerPhase::Up)] {
                for &(player, slot, view) in streams.iter().rev() {
                    input.push(at(tick, player, InputKind::Contact(slot, point(view, phase))));
                }
                input.admit(Tick(tick), fold, &mut queued);
                input.finish_tick();
            }
        }
        for fault in [None, Some(InputFault::FoldReportsPress)] {
            let mut input = Input::default();
            input.fault = fault;
            let mut queued = vec![];
            for (tick, fold) in [(0u64, true), (1, false), (2, true)] {
                for (player, name, down) in [(2u8, "b", true), (2, "a", true), (1, "", true), (2, "", true), (1, "ab", true), (0, "λ", true), (2, "a", false), (2, "a", true), (1, "b", false)] {
                    let kind = if down { InputKind::Pressed(name.into()) } else { InputKind::Released(name.into()) };
                    input.push(at(tick, player, kind));
                }
                input.admit(Tick(tick), fold, &mut queued);
                input.finish_tick();
            }
        }
        for run in 0..90usize {
            let mut input = Input::default();
            if run % 3 == 2 {
                let fault = FAULTS[(run / 3) % FAULTS.len()];
                if fault == InputFault::UnsavedPressBuffer {
                    input.volatile = Some(Vec::new());
                }
                input.fault = Some(fault);
            }
            let mut queued: Vec<crate::sim::QueuedArgs> = vec![];
            let mut tick = 0u64;
            for _ in 0..10 {
                // The host holds pointer and contact moves, some for this tick,
                // which a pushed pointer of the same view and slot consumes.
                if next() % 2 == 0 {
                    input.moves.clear();
                    for _ in 0..next() % 5 {
                        let x = next();
                        let pointer = Pointer {
                            position: [(x % 7) as i32 - 3, 2],
                            view_size: [64, 48],
                            view: views[(x >> 4) as usize % views.len()],
                            phase: PointerPhase::Move,
                            ray: None,
                        };
                        let kind = match (x >> 8) % 2 {
                            #[cfg(exact_game_two_contacts)]
                            1 => InputKind::Contact(
                                if x & 0x1000 == 0 { ContactSlot::First } else { ContactSlot::Second },
                                pointer,
                            ),
                            _ => InputKind::Pointer(pointer),
                        };
                        let at = Tick(tick + u64::from((x >> 16) % 3));
                        input.moves.push(InputEvent { at, player: Player((x >> 20) as u8 % 3), kind });
                    }
                }
                for _ in 0..next() % 8 {
                    let x = next();
                    let y = next();
                    let at = Tick(tick + u64::from(x % 4));
                    let player = Player((x >> 4) as u8 % 3);
                    let name = names[(x >> 8) as usize % names.len()].to_string();
                    let pointer = Pointer {
                        position: [(y % 64) as i32 - 32, (y >> 8) as i32 % 9],
                        view_size: [64, 48],
                        view: views[(x >> 12) as usize % views.len()],
                        phase: phases[(x >> 16) as usize % 4],
                        ray: (y & 0x100_0000 != 0).then_some(Ray { origin: [1, 2, 3], direction: [0, 0, -1] }),
                    };
                    let kind = match (x >> 20) % 12 {
                        0..=2 => InputKind::Pressed(name),
                        3 | 4 => InputKind::Released(name),
                        5 => InputKind::Axis(name, [f32::from_bits(y), -0.0]),
                        6 | 7 => InputKind::Pointer(pointer),
                        8 => InputKind::Arguments(vec![y as u8]),
                        9 => InputKind::Message(Inbound { topic: name, payload: vec![y as u8, 1] }),
                        #[cfg(exact_game_two_contacts)]
                        10 | 11 => InputKind::Contact(
                            if y & 1 == 0 { ContactSlot::First } else { ContactSlot::Second },
                            pointer,
                        ),
                        _ => InputKind::Pointer(pointer),
                    };
                    // A pointer or contact often arrives as a down, move and lift of
                    // one view in the same tick.
                    let mut burst = vec![kind];
                    if y & 0x200_0000 != 0 {
                        let again = |phase| match &burst[0] {
                            InputKind::Pointer(p) => Some(InputKind::Pointer(Pointer { phase, ..*p })),
                            #[cfg(exact_game_two_contacts)]
                            InputKind::Contact(s, p) => Some(InputKind::Contact(*s, Pointer { phase, ..*p })),
                            _ => None,
                        };
                        let patterns: [&[PointerPhase]; 4] = [
                            &[PointerPhase::Move, PointerPhase::Up],
                            &[PointerPhase::Up, PointerPhase::Down],
                            &[PointerPhase::Move, PointerPhase::Up, PointerPhase::Down],
                            &[PointerPhase::Cancel, PointerPhase::Down, PointerPhase::Move],
                        ];
                        let more: Vec<_> = patterns[(y >> 28) as usize % 4].iter().copied().filter_map(again).collect();
                        if let Some(InputKind::Pointer(p)) = burst.first_mut() {
                            p.phase = PointerPhase::Down;
                        }
                        #[cfg(exact_game_two_contacts)]
                        if let Some(InputKind::Contact(_, p)) = burst.first_mut() {
                            p.phase = PointerPhase::Down;
                        }
                        burst.extend(more.into_iter().take(1 + (y >> 26) as usize % 3));
                    }
                    if y & 0x400_0000 != 0 {
                        if let InputKind::Pressed(name) | InputKind::Released(name) = &burst[0] {
                            let name = name.clone();
                            burst.push(InputKind::Released(name.clone()));
                            burst.push(InputKind::Pressed(name));
                        }
                    }
                    for kind in burst {
                        let event = InputEvent { at, player, kind };
                        if input.check_press(&event).is_err() {
                            continue;
                        }
                        let arguments = matches!(event.kind, InputKind::Arguments(_));
                        let before = input.push(event);
                        if arguments {
                            queued.insert(before, (at, Rc::new(()), y & 2 != 0));
                        }
                    }
                }
                let fold = next() % 2 == 0;
                input.admit(Tick(tick), fold, &mut queued);
                snapshot(&mut sim, &input, tick);
                let x = next();
                if x % 3 == 0 {
                    input.player(Player((x >> 4) as u8 % 3)).consume(names[(x >> 8) as usize % names.len()]);
                }
                input.finish_tick();
                tick += gaps[(next() % gaps.len() as u32) as usize];
            }
        }
    }
}
