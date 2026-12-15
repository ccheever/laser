mod arena_probe {
    use super::*;
    use std::cell::Cell;
    use std::sync::atomic::{AtomicU32, Ordering};
    // ROWS
    thread_local!(static NESTED:Cell<bool>=Cell::new(false));
    static OWNER: AtomicU32 = AtomicU32::new(1);
    pub(super) fn nested() -> bool {
        NESTED.with(|n| n.replace(true))
    }
    pub(super) fn spec_arg(node: u64, s: &GestureSpec, p: ScrollPolicy, clipped: bool) -> Vec<u64> {
        let mut a = vec![node, p as u64, clipped as u64];
        a.extend(spec_row(s).map(f64::to_bits));
        a
    }
    fn event(e: &GestureEvent) -> [u64; 12] {
        let mut a = [0; 12];
        a[..4].copy_from_slice(&[
            e.gesture_id.0 as u64,
            e.node,
            e.kind as u64,
            e.time_s.to_bits(),
        ]);
        use GesturePayload::*;
        let (tag, x, y, v, w, vx, vy, n) = match e.payload {
            Tap { x, y, taps } => (0, x, y, taps as f64, 0., 0., 0., 0),
            LongPress {
                x,
                y,
                duration_s: d,
            } => (1, x, y, d, 0., 0., 0., 0),
            Pan {
                x,
                y,
                translation: t,
                velocity: v,
                pointers: n,
            } => (2, x, y, t[0], t[1], v[0], v[1], n),
            Pinch {
                focal: f,
                scale: v,
                scale_velocity: w,
            } => (3, f[0], f[1], v, w, 0., 0., 0),
            Rotate {
                focal: f,
                rotation_rad: v,
                angular_velocity_rad_s: w,
            } => (4, f[0], f[1], v, w, 0., 0., 0),
        };
        a[4] = tag;
        a[5..11].copy_from_slice(&[x, y, v, w, vx, vy].map(f64::to_bits));
        a[11] = n as u64;
        a
    }
    pub(super) fn record(
        a: &GestureArena,
        op: u8,
        arg: Vec<u64>,
        result: Result<(&[GestureEvent], u64), &GestureError>,
    ) {
        let owner = if a.probe_id.get() != 0 {
            a.probe_id.get()
        } else {
            let id = OWNER.fetch_add(1, Ordering::Relaxed);
            a.probe_id.set(id);
            id
        };
        let (events, extra, err, reason) = match result {
            Ok((ev, x)) => (ev, x, 0, ""),
            Err(e) => {
                use GestureError::*;
                let (tag, m) = match e {
                    InvalidSample(m) => (1, *m),
                    InvalidSpec(m) => (2, *m),
                    ContactLimitExceeded => (3, ""),
                    RecognizerLimitExceeded => (4, ""),
                    UnknownGesture => (5, ""),
                    ConflictingRelation(m) => (6, *m),
                    CyclicRelation => (7, ""),
                    DepthExceeded => (8, ""),
                    _ => panic!("{e:?}"),
                };
                (&[][..], 0, tag, m)
            }
        };
        let mut b = vec![op, err];
        b.extend(u16::try_from(arg.len()).unwrap().to_le_bytes());
        b.extend(u32::try_from(events.len()).unwrap().to_le_bytes());
        let deadline = a.next_deadline().map_or(u64::MAX, f64::to_bits);
        for x in [
            extra,
            a.next_gesture_id as u64,
            a.next_generation,
            a.now().to_bits(),
            a.active_contact_count() as u64,
            deadline,
        ] {
            b.extend(x.to_le_bytes());
        }
        for x in arg {
            b.extend(x.to_le_bytes());
        }
        for e in events {
            for x in event(e) {
                b.extend(x.to_le_bytes());
            }
        }
        b.extend(reason.as_bytes());
        let mut bytes = u32::try_from(b.len()).unwrap().to_le_bytes().to_vec();
        bytes.extend(b);
        println!(
            "ARENA {owner} {}",
            bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
        NESTED.with(|n| n.set(false));
    }
    // CASES
    #[test]
    fn tap_distance_and_pinch_anchor() {
        use PointerPhase::*;
        use ScrollPolicy::*;
        for x in [40.0f64.next_down(), 40.0, 40.0f64.next_up(), 80.0] {
            let mut a = GestureArena::new();
            a.register(5, GestureSpec::multi_tap(2), BlockScroll)
                .unwrap();
            a.step_down(PointerSample::new(1, Down, 0., 0., 0.), &[5])
                .unwrap();
            a.step(PointerSample::new(1, Up, 0., 0., 0.01)).unwrap();
            a.step_down(PointerSample::new(1, Down, x, 0., 0.02), &[5])
                .unwrap();
            a.step(PointerSample::new(1, Up, x, 0., 0.03)).unwrap();
            a.advance(0.5).unwrap();
        }
        for d in [1.0f64.next_down(), 1.0, 1.0f64.next_up()] {
            let mut a = GestureArena::new();
            let pinch = a.register(8, GestureSpec::pinch(), BlockScroll).unwrap();
            a.step_down(PointerSample::new(2, Down, 0., 0., 0.), &[8])
                .unwrap();
            a.step_down(PointerSample::new(3, Down, d, 0., 0.01), &[8])
                .unwrap();
            a.step(PointerSample::new(3, Move, 8., 0., 0.02)).unwrap();
            a.is_active(pinch);
            a.step(PointerSample::new(3, Up, 12., 0., 0.03)).unwrap();
        }
    }

    #[test]
    fn disable_and_replace() {
        use PointerPhase::*;
        use ScrollPolicy::*;
        let mut a = GestureArena::new();
        let pan = a
            .register(1, GestureSpec::pan(PanAxes::Horizontal), BlockScroll)
            .unwrap();
        assert_ne!(a.touch_action_for_node(1), TouchAction::AUTO);
        let _ = a.set_node_enabled(1, false);
        assert_eq!(a.touch_action_for_node(1), TouchAction::AUTO);
        let _ = a.step_down(PointerSample::new(1, Down, 0., 0., 0.), &[1]);
        let _ = a.step(PointerSample::new(1, Move, 50., 0., 0.01));
        assert!(!a.is_active(pan));
        let _ = a.set_node_enabled(1, true);
        assert_ne!(a.touch_action_for_node(1), TouchAction::AUTO);
        let _ = a.step_down(PointerSample::new(1, Down, 0., 0., 0.1), &[1]);
        let _ = a.step(PointerSample::new(1, Move, 50., 20., 0.2));
        assert!(a.is_active(pan));
        let _ = a.step_down(PointerSample::new(1, Down, 70., 20., 0.3), &[1]);
        let _ = a.step(PointerSample::new(1, Move, 120., 20., 0.4));
        let _ = a.step(PointerSample::new(1, Up, 125., 20., 0.5));
        let _ = a.step_down(PointerSample::new(1, Down, 0., 0., 0.6), &[1]);
        let _ = a.step(PointerSample::new(1, Move, 60., 0., 0.7));
        assert!(a.is_active(pan));
        let _ = a.set_node_enabled(1, false);
        let _ = a.interrupt_all(0.8);
    }
    #[test]
    fn removal() {
        use PointerPhase::*;
        use ScrollPolicy::*;
        let mut a = GestureArena::new();
        let pan = a
            .register(1, GestureSpec::pan(PanAxes::Any), BlockScroll)
            .unwrap();
        let _ = a.step_down(PointerSample::new(88, Down, 0., 0., 0.), &[1, 2]);
        let _ = a.step(PointerSample::new(88, Move, 50., 10., 0.1));
        assert!(a.is_active(pan));
        let _ = a.set_node_enabled(8, false);
        let _ = a.touch_action_for_node(8);
        let _ = a.unregister(pan, 0.2);
        assert!(!a.is_active(pan));
        let _ = a.set_node_enabled(8, true);
        let _ = a.step(PointerSample::new(88, Up, 50., 10., 0.3));
        let t = a.register(2, GestureSpec::tap(), BlockScroll).unwrap();
        let d = a
            .register(2, GestureSpec::multi_tap(2), BlockScroll)
            .unwrap();
        a.add_relation(Relation::RequireFailure {
            waiter: t,
            dependency: d,
        })
        .unwrap();
        let _ = a.step_down(PointerSample::new(2, Down, 0., 0., 0.4), &[2]);
        let _ = a.step(PointerSample::new(2, Up, 0., 0., 0.41));
        assert_eq!(a.unregister(d, 0.45).len(), 2);
        let _ = a.unregister(t, 0.5);
        let _ = a.scroll_arbitration(t, ScrollAxes::Both);
        let _ = a.register(3, GestureSpec::long_press(0.), DirectionalLock);
        let _ = a.step_down(PointerSample::new(3, Down, 4., 2., 1.), &[3]);
        let _ = a.detach_node(3);
        let _ = a.interrupt_all(1.);
    }
    #[test]
    fn seeded() {
        use PointerPhase::*;
        use ScrollPolicy::*;
        let mut state = 0x12345678u32;
        for k in 0..10u32 {
            let mut a = GestureArena::new();
            for (i, s) in [
                GestureSpec::tap(),
                GestureSpec::multi_tap(2),
                GestureSpec::long_press(0.2),
                GestureSpec::pan(PanAxes::Horizontal),
                GestureSpec::pan(PanAxes::Vertical),
                GestureSpec::pan(PanAxes::Any),
                GestureSpec::pinch(),
                GestureSpec::rotate(),
            ]
            .into_iter()
            .enumerate()
            {
                let node = u64::MAX - i as u64;
                let id = a
                    .register(
                        node,
                        s,
                        [
                            YieldToScroll,
                            BlockScroll,
                            SimultaneousWithScroll,
                            DirectionalLock,
                            HandoffScroll,
                        ][(k as usize + i) % 5],
                    )
                    .unwrap();
                for axes in [
                    ScrollAxes::None,
                    ScrollAxes::Horizontal,
                    ScrollAxes::Vertical,
                    ScrollAxes::Both,
                ] {
                    let _ = a.scroll_arbitration(id, axes);
                }
                let _ = a.touch_action_for_node(node);
            }
            let chain = (0..8).map(|i| u64::MAX - i).collect::<Vec<_>>();
            for i in 0..40 {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                let phase =
                    [Down, Move, Move, Move, Up, Cancel, LostCapture, Down][(state >> 29) as usize];
                let s = PointerSample::new(
                    state % 3,
                    phase,
                    (state % 700) as f64,
                    (state % 211) as f64,
                    i as f64 * 0.07,
                );
                if phase == Down {
                    let _ = a.step_down(s, &chain);
                } else {
                    let _ = a.step(s);
                }
            }
            let _ = a.interrupt_all(4.);
            let _ = a.detach_node(u64::MAX);
        }
        let mut a = GestureArena::new();
        let mut down = PointerSample::new(9, Down, 0., 0., 0.);
        let _ = a.step(down);
        let _ = a.step_down(
            PointerSample {
                phase: Move,
                ..down
            },
            &[],
        );
        down.edge.leading = -1.;
        let _ = a.step_down(down, &[]);
        down.x = f64::NAN;
        let _ = a.step_down(down, &[]);
        let _ = a.advance(f64::NAN);
        let _ = a.advance(1.);
        let _ = a.advance(0.);
        let _ = a.add_relation(Relation::Simultaneous(GestureId(8), GestureId(9)));
        let _ = a.add_relation(Relation::Simultaneous(GestureId(8), GestureId(8)));
        let _ = a.register(1, GestureSpec::multi_tap(0), BlockScroll);
        for _ in 0..255 {
            a.register(1, GestureSpec::tap(), BlockScroll).unwrap();
        }
        let _ = a.register_photo_pair(2, GestureSpec::pan(PanAxes::Any), BlockScroll, false);
        let _ = a.register(3, GestureSpec::tap(), BlockScroll);
        let _ = a.register(4, GestureSpec::tap(), BlockScroll);
    }
}
