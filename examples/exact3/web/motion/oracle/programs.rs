// Additional typed inputs outside the page's fixed constructors.
#[test]
fn zz_programs() {
    let mut m = Motion::new();
    let mut program = GestureProgram::sheet_detents(31, Property::Height, vec![0., 100.], 0.2);
    let GestureProgram::Single(ref mut p) = program else {
        unreachable!()
    };
    p.initial_value = Some(Value::scalar(20.));
    p.input_scale = 2.;
    p.bounds = TransferBounds::Clamp { min: 10., max: 90. };
    p.haptics = vec![HapticThreshold {
        value: 50.,
        hysteresis: 1.,
        kind: HapticKind::ImpactLight,
        direction: CrossingDirection::Rising,
    }];
    p.companions = vec![CompanionBinding {
        node: 32,
        property: Property::Opacity,
        map: RangeMap {
            in_min: 0.,
            in_max: 80.,
            out_min: 0.,
            out_max: 1.,
            clamp: true,
        },
    }];
    let mut invalid = program.clone();
    if let GestureProgram::Single(ref mut p) = invalid {
        p.input_scale = 0.;
    }
    assert!(m.register_gesture_program(invalid).is_err());
    let id = m.register_gesture_program(program).unwrap();
    assert_eq!(id.0, 1);
    let step = |m: &mut Motion, ph, y, t| {
        m.gesture_pointer(PointerSample::new(1, ph, 40., y, t), &[31])
            .unwrap()
    };
    use PointerPhase::*;
    step(&mut m, Down, 0., 0.);
    step(&mut m, Move, 10., 0.01);
    let changed = step(&mut m, Move, 50., 0.02);
    assert_eq!(changed.len(), 4);
    step(&mut m, Up, 50., 0.03);
    m.remove_gesture_program(id);
    m.observe(31, [0., 0., 0., 0., 1., 0., 1.], None, 0.04)
        .unwrap();
    let mut rest = GestureProgram::default_swipe(31, CommitDirection::Positive);
    if let GestureProgram::Single(ref mut p) = rest {
        p.release = ReleaseRule::ReturnToRest;
        p.bounds = TransferBounds::Unbounded;
        p.channel = InputChannel::PanXY;
        p.spring = None;
        p.haptics.clear();
    }
    let id = m.register_gesture_program(rest).unwrap();
    step(&mut m, Down, 0., 0.05);
    step(&mut m, Move, 10., 0.06);
    step(&mut m, Move, 30., 0.07);
    step(&mut m, Up, 30., 0.08);
    m.remove_gesture_program(id);
    let id = m
        .register_gesture_program(GestureProgram::photo_transform(31, [10., 20.], 0.5, 4.))
        .unwrap();
    step(&mut m, Down, 0., 0.1);
    step(&mut m, Move, 20., 0.11);
    step(&mut m, Cancel, 20., 0.12);
    m.remove_gesture_program(id);
}

#[test]
fn zz_transition_interruption() {
    let mut m = Motion::new();
    let node = 15;
    assert!(m.transitions(node, "translate 1s linear"));
    let update = |m: &mut Motion, x, now| {
        m.observe(node, [x, 0., 0., 0., 1., 0., 1.], None, now)
            .unwrap()
    };
    update(&mut m, 0., 0.);
    update(&mut m, 80., 0.125);
    let mut ops = Vec::new();
    m.lower(0.375, &mut ops).unwrap();
    assert!(ops.is_empty());
    assert_eq!(m.engine.value(node, Property::Translate).unwrap().x, 20.);
    assert_eq!(m.settle_time(), Some(1.125));
    update(&mut m, 0., 0.375);
    m.lower(0.5, &mut ops).unwrap();
    assert_eq!(m.engine.value(node, Property::Translate).unwrap().x, 10.);
    assert!(m.transitions(node, "translate -exact-spring(180, 12, 1)"));
    update(&mut m, 45., 0.525);
    assert!(m
        .engine
        .spring_descriptor(node, Property::Translate)
        .is_some());
    m.lower(0.55, &mut ops).unwrap();
    assert!(!ops.is_empty());
}

#[test]
fn zz_pair_channels() {
    use PointerPhase::*;
    for (channel, property) in [
        (InputChannel::PinchScale, Property::Scale),
        (InputChannel::RotateRadians, Property::Rotate),
    ] {
        let mut m = Motion::new();
        m.observe(47, [0., 0., 0., 0., 1., 0., 1.], None, 0.)
            .unwrap();
        let mut program = GestureProgram::default_swipe(47, CommitDirection::Either);
        if let GestureProgram::Single(ref mut p) = program {
            p.property = property;
            p.channel = channel;
            p.bounds = TransferBounds::Unbounded;
            p.release = ReleaseRule::ReturnToRest;
            p.haptics.clear();
        }
        let id = m.register_gesture_program(program).unwrap();
        assert_eq!(m.gesture_touch_action(47).bits(), 15);
        let mut seen = Vec::new();
        for (i, (pointer, phase, x, y)) in [
            (1, Down, 40., 20.),
            (2, Down, 80., 20.),
            (2, Move, 120., 20.),
            (2, Move, 120., 100.),
            (2, Move, 40., 100.),
            (2, Up, 40., 100.),
            (1, Up, 40., 20.),
        ]
        .into_iter()
        .enumerate()
        {
            seen.extend(
                m.gesture_pointer(
                    PointerSample::new(pointer, phase, x, y, i as f64 / 100.),
                    &[47],
                )
                .unwrap(),
            );
        }
        assert!(seen
            .iter()
            .any(|e| matches!(e,GestureProgramEvent::Present{property:p,..} if *p==property)));
        assert!(seen.iter().any(|e| matches!(
            e,
            GestureProgramEvent::Lifecycle {
                kind: GestureEventKind::Ended,
                ..
            }
        )));
        m.remove_gesture_program(id);
    }
}

#[test]
fn zz_diagnostics() {
    let mut m = Motion::new();
    for dsl in [
        "",
        "tap(",
        "???",
        "pan(x); pan(y); simultaneous(0,0)",
        "pan; pan; sequence(0,1); sequence(1,0)",
        "tap; pan; exclusive(0,1); simultaneous(1,0)",
        "detents(height, 100, 10)",
        "tap(slop=-1)",
    ] {
        assert!(m.register_gesture_dsl(23, dsl).is_err());
    }
    assert!(matches!(
        m.gesture_advance(-1.),
        Err(GestureError::InvalidSample(_))
    ));
    assert!(matches!(
        m.gesture_pointer(
            PointerSample::new(1, PointerPhase::Down, f64::INFINITY, 0., 0.),
            &[]
        ),
        Err(GestureError::InvalidSample(_))
    ));
    for i in 1..=16 {
        m.gesture_pointer(PointerSample::new(i, PointerPhase::Down, 2., 2., 0.), &[])
            .unwrap();
    }
    assert!(matches!(
        m.gesture_pointer(PointerSample::new(17, PointerPhase::Down, 2., 2., 0.), &[]),
        Err(GestureError::ContactLimitExceeded)
    ));
}

#[test]
fn zz_takeover() {
    use PointerPhase::*;
    for pair in [false, true] {
        let mut m = Motion::new();
        m.observe(93, [0., 0., 0.25, 0.5, 1., 0., 1.], None, 0.)
            .unwrap();
        let program = if pair {
            GestureProgram::photo_transform(93, [10., 20.], 0.5, 4.)
        } else {
            GestureProgram::default_swipe(93, CommitDirection::Positive)
        };
        m.register_gesture_program(program).unwrap();
        let step = |m: &mut Motion, phase, x, t| {
            m.gesture_pointer(PointerSample::new(1, phase, x, 20., t), &[93])
                .unwrap()
        };
        step(&mut m, Down, 40., 0.);
        step(&mut m, Move, 60., 0.01);
        step(&mut m, Move, 90., 0.02);
        let value = Value::new(110., 10.);
        let (serial, _) = m
            .begin(93, Property::Translate, value, 0.025)
            .unwrap()
            .unwrap();
        step(&mut m, Move, 130., 0.03);
        step(&mut m, Up, 130., 0.04);
        assert!(m.live(serial));
        assert_eq!(m.engine.value(93, Property::Translate), Some(value));
        assert!(m.end(serial, None, 0.05).unwrap());
    }
}

#[test]
fn zz_wire_maps() {
    use codec::*;
    for (n, p) in [
        Property::Translate,
        Property::Scale,
        Property::Rotate,
        Property::Opacity,
        Property::Height,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(property_from_u32(n as u32), Some(p));
        assert_eq!(property_to_f64(p), n as f64);
    }
    assert_eq!(property_from_u32(5), None);
    assert_eq!(property_to_f64(Property::R), -1.);
    assert_eq!(commit_direction_from_u32(2), Some(CommitDirection::Either));
    assert_eq!(commit_direction_from_u32(3), None);
    assert_eq!(pointer_phase_from_u32(4), Some(PointerPhase::LostCapture));
    assert_eq!(pointer_phase_from_u32(5), None);
    assert_eq!(event_kind_to_f64(GestureEventKind::Cancelled), 3.);
    assert_eq!(haptic_kind_to_f64(HapticKind::ImpactMedium), 2.);
    assert_eq!(touch_action_to_u32(TouchAction::from_bits(63)), 63);
}

#[test]
fn zz_validation_order() {
    let mut m = Motion::default();
    let cue = HapticThreshold {
        value: 1.,
        hysteresis: 0.,
        kind: HapticKind::Selection,
        direction: CrossingDirection::Rising,
    };
    let companion = CompanionBinding {
        node: 9,
        property: Property::Opacity,
        map: RangeMap {
            in_min: 0.,
            in_max: 1.,
            out_min: 0.,
            out_max: 1.,
            clamp: true,
        },
    };
    let GestureProgram::Single(mut program) =
        GestureProgram::sheet_detents(5, Property::Height, vec![0., 10.], 0.2)
    else {
        unreachable!()
    };
    let check = |m: &mut Motion, p: &SingleProgram| {
        m.register_gesture_program(GestureProgram::Single(p.clone()))
    };
    program.input_scale = 0.;
    program.companions = vec![companion; 5];
    program.haptics = vec![cue; 17];
    program.release = ReleaseRule::SnapDetents {
        detents: (0..17).map(f64::from).collect(),
        projection_tau_s: 0.,
    };
    assert_eq!(
        check(&mut m, &program),
        Err(GestureError::InvalidSpec(
            "input_scale must be finite and non-zero"
        ))
    );
    program.input_scale = 1.;
    assert!(check(&mut m, &program).is_err());
    program.release = ReleaseRule::SnapDetents {
        detents: (0..16).map(f64::from).collect(),
        projection_tau_s: 0.,
    };
    program.spring = Some(SpringConfig {
        stiffness: 0.,
        damping: 1.,
        mass: 1.,
    });
    assert_eq!(
        check(&mut m, &program),
        Err(GestureError::InvalidSpec("invalid fallback SpringConfig"))
    );
    program.spring = None;
    assert!(check(&mut m, &program).is_err());
    program.haptics.pop();
    program.haptics[15].hysteresis = -1.;
    assert!(check(&mut m, &program).is_err());
    program.haptics[15].hysteresis = 0.;
    assert!(check(&mut m, &program).is_err());
    program.companions.pop();
    assert_eq!(check(&mut m, &program), Ok(ProgramId(1)));
    assert!(m
        .gesture_pointer(
            PointerSample::new(1, PointerPhase::Down, f64::NAN, 0., -1.),
            &[]
        )
        .is_err());
    let mut sample = PointerSample::new(1, PointerPhase::Down, 10., 20., 0.);
    sample.edge.leading = -1.;
    assert!(m.gesture_pointer(sample, &[]).is_err());
    sample.edge.leading = 0.;
    assert!(m.gesture_pointer(sample, &[]).is_ok());
    assert!(m.gesture_advance(1.).is_ok());
    assert!(m.gesture_advance(0.).is_err());
}

#[test]
fn zz_audit_clock() {
    let mut m = Motion::new();
    assert!(m.transitions(7, "translate 100ms, scale 100ms"));
    m.observe(7, [0., 0., 0., 0., 1., 0., 1.], None, 0.5)
        .unwrap();
    let pair = [0., 0., 1.];
    assert!(matches!(
        m.begin_pair(7, pair, f64::from_bits(0.5f64.to_bits() - 1)),
        Err(EngineError::ClockWentBackwards)
    ));
    let (a, b, values) = m.begin_pair(7, pair, 0.5).unwrap().unwrap();
    assert_eq!(b, a + 1);
    assert_eq!(values, pair);
}

#[test]
fn zz_audit_springs() {
    for translate in [true, false] {
        let mut m = Motion::new();
        let name = if translate { "translate" } else { "opacity" };
        assert!(m.transitions(1, &format!("{name} -exact-spring(180, 12, 1)")));
        let mut out = Vec::new();
        let values = |w, opacity| [0., 0., 0., w, 1., 0., opacity];
        let (start, end, first, next, time, lower) = if translate {
            (
                values(10., 1.),
                values(50., 1.),
                0.,
                values(90., 1.),
                0.2,
                0.2,
            )
        } else {
            (
                values(0., 0.),
                values(0., 1.),
                0.5,
                values(0., 0.8),
                0.1,
                0.5,
            )
        };
        m.observe(1, start, None, 0.).unwrap();
        m.observe(1, end, None, 0.).unwrap();
        m.lower(first, &mut out).unwrap();
        out.clear();
        m.observe(1, next, None, time).unwrap();
        m.lower(lower, &mut out).unwrap();
        assert!(!out.is_empty());
    }
}

#[test]
fn zz_audit_exclusive() {
    let mut m = Motion::new();
    assert!(matches!(
        m.register_gesture_dsl(1, "tap; tap; exclusive(0, 1); exclusive(1, 0)"),
        Err(GestureError::ConflictingRelation(
            "opposite Exclusive relation already registered"
        ))
    ));
}

#[test]
fn zz_pair_finite() {
    let mut m = Motion::new();
    assert!(m.transitions(7, "translate 100ms, scale 100ms"));
    m.observe(7, [0., 0., 0., 0., 1., 0., 1.], None, 0.)
        .unwrap();
    let (s, _, _) = m.begin_pair(7, [0., 0., 1.], 0.1).unwrap().unwrap();
    for (i, v) in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY]
        .into_iter()
        .enumerate()
    {
        for c in 0..3 {
            let mut pair = [3., 4., 1.];
            pair[(c + 2) % 3] = v;
            assert!(matches!(
                m.update_pair(s, pair, 0.2 + i as f64 / 10.),
                Err(EngineError::NonFinite)
            ));
        }
    }
    assert!(m.update_pair(s, [3., 4., f64::MAX], 0.5).unwrap());
    assert!(m.update_pair(s, [3., 4., 1.], 0.6).unwrap());
}

#[test]
fn zz_manual_and_gesture_serials() {
    use PointerPhase::*;
    let mut m = Motion::new();
    for id in [20, 21] {
        assert!(m.transitions(id, "translate 100ms"));
        m.observe(id, [0., 0., 0., 0., 1., 0., 1.], None, 0.)
            .unwrap();
    }
    let (manual, _) = m
        .begin(20, Property::Translate, Value::ZERO, 0.)
        .unwrap()
        .unwrap();
    m.register_gesture_dsl(21, "pan").unwrap();
    for (phase, x, time) in [(Down, 10., 0.1), (Move, 60., 0.12), (Move, 90., 0.14)] {
        let events = m
            .gesture_pointer(PointerSample::new(1, phase, x, 10., time), &[21])
            .unwrap();
        if time == 0.14 {
            assert!(!events.is_empty());
        }
    }
    let pan = manual + 1;
    assert_eq!(m.held(pan), None);
    assert!(!m.live(pan));
    assert_eq!(m.measured(pan, 0.15).x, 0.);
    assert!(!m.track(pan, 0.15, Value::new(5., 5.)));
    assert!(!m.update(pan, Value::new(5., 5.), 0.15).unwrap());
    assert!(!m.end(pan, None, 0.16).unwrap());
    assert_eq!(m.held(manual), Some((20, Property::Translate)));
    assert!(m.live(manual));
    assert!(m.track(manual, 0.15, Value::new(5., 5.)));
    assert!(m.update(manual, Value::new(5., 5.), 0.16).unwrap());
    assert!(m.end(manual, None, 0.17).unwrap());
    assert!(!m.gesture_cancel_node(21).is_empty());
    assert!(m.gesture_next_deadline().is_none());
}

#[test]
fn zz_photo_clamp() {
    use PointerPhase::*;
    for speed in [5000., 9999., 10000., 10001., 20000., -20000.] {
        let mut m = Motion::new();
        assert!(m.transitions(22, "translate 100ms, scale 100ms"));
        m.observe(22, [0., 0., 0., 0., 1., 0., 1.], None, 0.)
            .unwrap();
        m.register_gesture_dsl(22, "photo-transform").unwrap();
        let mut velocity = None;
        for i in 0..=8 {
            let time = 0.008 * i as f64;
            let phase = match i {
                0 => Down,
                8 => Up,
                _ => Move,
            };
            for id in [1, 2] {
                let t = time.min(0.056);
                let x = 100. * id as f64 + speed * t;
                let sample = PointerSample::new(id, phase, x, 100. - 3500. * t, time);
                for e in m.gesture_pointer(sample, &[22]).unwrap() {
                    if let GestureProgramEvent::Lifecycle {
                        property: Property::Translate,
                        kind: GestureEventKind::Ended,
                        velocity: v,
                        ..
                    } = e
                    {
                        velocity = Some(v);
                    }
                }
            }
        }
        let [vx, vy] = velocity.unwrap();
        assert!(vx.abs() <= 10000. && vy.abs() <= 10000.);
        if speed.abs() > 10000. {
            assert_eq!(vx, speed.signum() * 10000.);
        }
        if speed.abs() < 10000. {
            assert!(vx.abs() < 10000.);
        }
    }
}

#[test]
fn zz_velocity_w_cache() {
    let mut m = Motion::new();
    assert!(m.transitions(24, "translate -exact-spring(180, 12, 1)"));
    m.observe(24, [0., 0., 0., 0., 1., 0., 1.], None, 0.)
        .unwrap();
    let mut out = Vec::new();
    for w in [5., 6.] {
        let v = Some(Value::four(0., 0., 0., w));
        if w == 6. {
            m.observe(24, [50., 0., 0., 10., 1., 0., 1.], v, 0.1)
                .unwrap();
        }
        m.observe(24, [100., 0., 0., 10., 1., 0., 1.], v, 0.1)
            .unwrap();
        out.clear();
        m.lower(0.1, &mut out).unwrap();
        assert_eq!(out.len(), 2011);
        out.clear();
        m.lower(0.1, &mut out).unwrap();
        assert!(out.is_empty());
    }
}

#[test]
fn zz_sparse_nodes() {
    // Drop a middle node while both old and replacement stop tables
    // are live. Force reuse with high, low and adjacent unsigned IDs.
    let mut m = Motion::new();
    let observe =
        |m: &mut Motion, id, x, t| m.observe(id, [x, 0., 0., 0., 1., 0., 1.], None, t).unwrap();
    let curve = "translate 1s linear(0, 0.25 50%, 1)";
    for id in [42, 7, u64::MAX, 0, 1 << 63] {
        assert!(m.transitions(id, curve));
        observe(&mut m, id, 0., 0.);
        observe(&mut m, id, 10., 0.);
    }
    let ids = m.register_gesture_dsl(42, "tap").unwrap();
    assert!(m.transitions(u64::MAX, "translate 1s linear(0, 0.75 50%, 1)"));
    m.remove(7);
    m.remove(42);
    m.remove_gesture_program(ids[0]);
    let mut out = Vec::new();
    m.lower(0.5, &mut out).unwrap();
    assert!(out.is_empty());
    assert_eq!(
        m.engine.value(u64::MAX, Property::Translate).unwrap().x,
        2.5
    );
    observe(&mut m, u64::MAX, 20., 0.5);
    m.lower(1., &mut out).unwrap();
    assert_eq!(
        m.engine.value(u64::MAX, Property::Translate).unwrap().x,
        15.625
    );
    for id in [0, u64::MAX, 1 << 63] {
        m.remove(id);
    }
    for id in [9, 1, 8, 2, 7] {
        assert!(m.transitions(id, "opacity -exact-spring(180, 12, 1)"));
        observe(&mut m, id, 0., 1.);
    }
    m.remove(1);
    m.remove(8);
    m.remove(2);
    for id in [9, 7] {
        m.observe(id, [0., 0., 0., 0., 1., 0., 0.], None, 1.)
            .unwrap();
    }
    m.lower(1., &mut out).unwrap();
    assert_eq!(out[1], 7.);
    assert_eq!(out[7 + out[6] as usize * 4 + 1], 9.);
}
