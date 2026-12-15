pub(crate) fn apply_recognizer_event_inner(
    pid: super::ProgramId,
    node: u64,
    active: &mut Option<crate::HoldToken>,
    ev: super::GestureEvent,
    now: f64,
    engine: &mut crate::Engine,
    out: &mut Vec<super::GestureProgramEvent>,
) -> Result<(), super::GestureError> {
    let observed = engine.value(node, crate::Property::Translate).is_some();
    let prior = active.is_some();
    let first = out.len();
    let result = unobserved_event(pid, node, active, ev, now, engine, out);
    commit_probe::events(ev, observed, prior, active.is_some(), &out[first..]);
    result
}
pub(crate) use apply_recognizer_event_inner as apply_recognizer_event;
#[cfg(test)]
mod commit_probe {
    use super::*;
    use crate::gesture::{GestureEvent, GesturePayload, GestureProgramEvent as Event};
    // ROWS
    fn emit(r: &[u8]) {
        println!(
            "COMMIT {:04x}{}",
            (u16::try_from(r.len()).unwrap()).to_le().swap_bytes(),
            r.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    fn vector(c: &GestureCommit) {
        let row = CommitRow::new(&c.kind);
        let mut data = vec![
            0,
            row.tag as u8,
            row.has_before as u8,
            c.wire_id() as u8,
            c.is_valid() as u8,
        ];
        assert_eq!(c.wire_id(), c.kind.wire_id());
        assert_eq!(c.is_valid(), c.kind.is_valid());
        for x in row.values {
            data.extend(x.to_bits().to_le_bytes());
        }
        for s in row.strings {
            data.extend((s.len() as u32).to_le_bytes());
            data.extend(s.as_bytes());
        }
        let text = c.format_payload();
        assert_eq!(text, c.kind.format_payload());
        data.extend(text.bytes());
        emit(&data);
    }
    impl GestureCommit {
        fn trace_wire_id(&self) -> u32 {
            vector(self);
            self.wire_id()
        }
        fn trace_payload(&self) -> String {
            vector(self);
            self.format_payload()
        }
        fn trace_valid(&self) -> bool {
            vector(self);
            self.is_valid()
        }
    }
    pub(super) fn events(
        e: GestureEvent,
        observed: bool,
        prior: bool,
        after: bool,
        output: &[Event],
    ) {
        let (kind, taps, v) = match e.payload {
            GesturePayload::Tap { taps, .. } => (0, taps, [0.; 2]),
            GesturePayload::LongPress { .. } => (1, 0, [0.; 2]),
            GesturePayload::Pan { velocity, .. } => (2, 0, velocity),
            _ => (3, 0, [0.; 2]),
        };
        let mut result = vec![
            1,
            kind,
            e.kind as u8,
            taps,
            observed as u8,
            prior as u8,
            after as u8,
        ];
        for x in v {
            result.extend(x.to_bits().to_le_bytes());
        }
        for ev in output {
            match ev {
                Event::Lifecycle {
                    velocity,
                    committed,
                    ..
                } => {
                    result.push(if *committed { 13 } else { 8 });
                    for x in velocity {
                        result.extend(x.to_bits().to_le_bytes());
                    }
                }
                Event::Haptic(_) => result.push(3),
                Event::Present { .. } => result.push(9),
                Event::Commit(c) => {
                    vector(c);
                    result.push(match c.kind {
                        GestureCommitKind::DoubleTap => 1,
                        GestureCommitKind::LongPress => 2,
                        GestureCommitKind::PanRelease { .. } => 12,
                        _ => unreachable!(),
                    });
                }
            }
        }
        emit(&result)
    }
    #[test]
    fn seeded() {
        use GestureCommitKind::*;
        let write = |kind| vector(&GestureCommit { node: 9, kind });
        for k in [SwipeRight, SwipeLeft, DoubleTap, LongPress] {
            write(k);
        }
        let mut seed = 7081u64;
        for i in 0..96 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let x = match i {
                0 => -0.,
                1 => 0.,
                2 => f64::NAN,
                3 => f64::INFINITY,
                4 => f64::NEG_INFINITY,
                5 => f64::MAX,
                6 => f32::MAX as f64,
                7 => f64::from_bits(1),
                8 => f64::from_bits(0x47efffffe0000001),
                9 => f64::from_bits(0x3690000000000000),
                10 => f64::from_bits(0x3690000000000001),
                _ => f64::from_bits(seed),
            };
            write(DetentRelease {
                target: x,
                velocity: -1.5,
            });
            write(HeightRelease {
                height: x,
                velocity: 1.,
            });
            write(PanRelease { vx: 2., vy: x });
            write(TransformRelease {
                x: 2.,
                y: 3.,
                scale: x,
                vx: 4.,
                vy: -0.,
                vscale: 1.,
            });
        }
        for item in [
            "".into(),
            "abc".into(),
            "漢λ".into(),
            (0u8..=127).map(char::from).collect(),
            "a".repeat(1008),
            "a".repeat(1009),
            "a".repeat(1010),
            "\n".repeat(510),
        ] {
            for before in [None, Some(item.clone()), Some("x".to_string())] {
                for from in ["f", ""] {
                    write(ReorderDrop(Box::new(ReorderDropCommit {
                        item_key: item.clone(),
                        before_key: before.clone(),
                        from_list_id: from.into(),
                        to_list_id: "t".into(),
                    })));
                }
            }
        }
    }
    #[test]
    fn sequences() {
        use crate::gesture::{GestureEventKind::*, GestureId, ProgramId};
        for payload in [
            GesturePayload::Tap {
                x: 0.,
                y: 0.,
                taps: 1,
            },
            GesturePayload::Tap {
                x: 0.,
                y: 0.,
                taps: 2,
            },
            GesturePayload::LongPress {
                x: 0.,
                y: 0.,
                duration_s: 0.2,
            },
            GesturePayload::Pan {
                x: 0.,
                y: 0.,
                translation: [1., 2.],
                velocity: [-12345., f64::INFINITY],
                pointers: 1,
            },
        ] {
            let mut engine = crate::Engine::new();
            let mut active = None;
            for kind in [Changed, Ended, Began, Changed, Cancelled, Began, Ended] {
                let ev = GestureEvent {
                    gesture_id: GestureId(1),
                    node: 1,
                    kind,
                    time_s: 0.,
                    payload,
                };
                apply_recognizer_event(
                    ProgramId(0),
                    1,
                    &mut active,
                    ev,
                    0.,
                    &mut engine,
                    &mut vec![],
                )
                .unwrap();
            }
        }
    }
    // CASES
}
