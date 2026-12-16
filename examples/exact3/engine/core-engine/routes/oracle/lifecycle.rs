#![allow(dead_code)]
mod k {
    include!("abi/routes.rs");
}
mod replay {
    use super::k::*;
    type Node = u32;
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum DialogAction {
        ShowModal = 3,
        Close = 4,
    }
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct DialogCommand {
        target: u32,
        action: DialogAction,
    }
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Acknowledgement {
        session: u64,
        revision: u64,
        generation: u32,
    }
    impl Acknowledgement {
        fn new(session: u64, revision: u64, generation: u32) -> Self {
            Self {
                session,
                revision,
                generation,
            }
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Verdict {
        Accepted,
        Dropped,
    }
    struct Revision {
        header: Acknowledgement,
    }
    // STATE
    #[derive(Default)]
    struct View {
        dialogs: DialogState,
    }
    struct Engine {
        view: View,
        ok: bool,
    }
    impl Engine {
        fn acknowledge(&self, _: Acknowledgement) -> Verdict {
            if self.ok {
                Verdict::Accepted
            } else {
                Verdict::Dropped
            }
        }
        // METHODS
    }
    fn word(c: &DialogCommand) -> u64 {
        (c.action as u64) << 32 | c.target as u64
    }
    pub fn compare() {
        let mut s = 1209u64;
        let mut engine = Engine {
            view: View::default(),
            ok: true,
        };
        let mut state = CeRoutesFlight::default();
        let mut pending = Vec::new();
        let mut flight = Vec::new();
        let mut ids = Vec::new();
        let mut hits = [0; 3];
        let mut runs = 0;
        for i in 0..1_000_000 {
            runs += 1;
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let h = Acknowledgement::new(s, s.rotate_left(21), s as u32);
            let d = &mut engine.view.dialogs;
            match s % 14 {
                0 => {
                    d.selected = s & 16 != 0;
                    ce_routes_select_dialog(d.selected, true, true, &mut state).unwrap();
                }
                1 => {
                    d.clear_open();
                    assert_eq!(ce_routes_release_dialog(true, &mut state).unwrap(), 15);
                }
                2 => assert_eq!(
                    d.discard_replay(),
                    ce_routes_release_dialog(false, &mut state).unwrap() != 0
                ),
                3..=6 => {
                    let c = DialogCommand {
                        target: (s >> 32) as u32,
                        action: if s & 32 == 0 {
                            DialogAction::Close
                        } else {
                            DialogAction::ShowModal
                        },
                    };
                    pending.resize(state.pending as usize, 0);
                    pending.push(word(&c));
                    state.pending += 1;
                    d.pending.push(c);
                }
                7..=9 => {
                    let rev = (s & 48 != 0).then_some(Revision { header: h });
                    engine.bind_dialog_revision(rev.as_ref());
                    flight.resize(state.pending.max(state.bound.count) as usize, 0);
                    assert!(ce_routes_deliver(
                        true,
                        rev.is_some(),
                        h.session,
                        h.revision,
                        h.generation,
                        &pending,
                        &mut flight,
                        &mut state
                    )
                    .unwrap());
                }
                10..=12 => {
                    let shown = if s & 16 == 0 {
                        h
                    } else {
                        d.in_flight.as_ref().map_or(h, |p| p.0)
                    };
                    let mut dst = vec![0; state.bound.count as usize];
                    let emit = s % 14 != 10;
                    engine.ok = !emit || s & 32 != 0;
                    let reply = ce_routes_receive(
                        engine.ok,
                        emit,
                        shown.session,
                        shown.revision,
                        shown.generation,
                        &flight,
                        &mut dst,
                        &mut state,
                    )
                    .unwrap();
                    hits[reply as usize] += 1;
                    if emit {
                        let got = match reply {
                            0 => Err(Verdict::Dropped),
                            1 => Ok(vec![]),
                            2 => Ok(dst),
                            _ => unreachable!(),
                        };
                        let want = engine
                            .acknowledge_dialogs(shown)
                            .map(|commands| commands.iter().map(word).collect());
                        assert_eq!(got, want);
                    } else {
                        engine.clear_dialog_flight(shown);
                    }
                }
                _ => {
                    let id = (i + 1) as u32;
                    let (name, action) = if s & 32 == 0 {
                        ("showModal", DialogAction::ShowModal)
                    } else {
                        ("close", DialogAction::Close)
                    };
                    ids.resize(state.names as usize + 1, 0);
                    assert!(
                        ce_routes_enqueue_dialog(name.as_bytes(), id, &mut state, &mut ids)
                            .unwrap()
                    );
                    if d.selected {
                        d.pending_ids.push((action, id.to_string()));
                    }
                }
            }
            let d = &engine.view.dialogs;
            assert_eq!(state.selected, d.selected);
            assert_eq!(state.names as usize, d.pending_ids.len());
            assert_eq!(state.pending as usize, d.pending.len());
            assert_eq!(state.active, d.in_flight.is_some());
            if let Some((ack, cmds)) = &d.in_flight {
                assert_eq!(
                    Acknowledgement::new(
                        state.bound.session,
                        state.bound.revision,
                        state.bound.generation
                    ),
                    *ack
                );
                assert!(flight[..state.bound.count as usize]
                    .iter()
                    .copied()
                    .eq(cmds.iter().map(word)));
            } else {
                assert_eq!(state.bound.count, 0)
            }
            assert_eq!(
                ce_routes_dialog_count(&state, 0).unwrap() as usize,
                engine.pending_dialog_command_count()
            );
            assert_eq!(
                ce_routes_dialog_count(&state, 1).unwrap() != 0,
                engine.has_pending_dialog_commands()
            );
            assert_eq!(
                ce_routes_dialog_count(&state, 2).unwrap() != 0,
                engine.has_resolved_dialog_commands()
            );
            assert_eq!(
                ce_routes_showing(&state, &ids, &pending, &flight).unwrap(),
                engine.has_pending_dialog_show()
            );
        }
        assert!(hits.iter().all(|n| *n > 0));
        println!("{runs} {} {} {}", hits[0], hits[1], hits[2]);
    }
}
fn main() {
    replay::compare()
}
