// Exercise each parameter separately. Normalize only NaN results.
pub fn float_probe() {
    use core::ptr::{null, null_mut};
    use GestureProgramEvent::*;
    fn bits(x: f64) -> u64 {
        if x.is_nan() {
            f64::NAN.to_bits()
        } else {
            x.to_bits()
        }
    }
    for now in [0.0_f64, -0.0] {
        for clock in [0.0_f64, -0.0] {
            let (a, b) = std::hint::black_box((now, clock));
            #[cfg(not(adapted))]
            let t = a.max(b);
            #[cfg(adapted)]
            let t = clock_time(a, b, false);
            println!("max {} {} {}", bits(a), bits(b), bits(t));
        }
    }
    extern "C" fn query(ctx: *mut c_void, _: u32, out: *mut f64) -> bool {
        unsafe {
            core::ptr::copy_nonoverlapping(ctx.cast::<f64>(), out, 9);
        }
        true
    }
    unsafe extern "C" fn visit(
        snapshot: *const c_void,
        ctx: *mut c_void,
        emit: Option<crate::ExactReorderRowEmit>,
    ) {
        for row in &*snapshot.cast::<[crate::ExactReorderRow; 2]>() {
            emit.unwrap()(ctx, row, b"k".as_ptr(), 1);
        }
    }
    fn check_event(s: &mut AppleGestureSession, v: Value, velocity: [f64; 2]) {
        let target = Some(v);
        let events = vec![
            Lifecycle {
                program_id: ProgramId(45),
                node: 0,
                property: Property::Translate,
                kind: GestureEventKind::Ended,
                committed_target: target,
                committed: true,
                velocity,
            },
            Present {
                program_id: ProgramId(27),
                node: u64::MAX,
                property: Property::Scale,
                value: v,
            },
            Haptic(HapticCue {
                node: 47,
                kind: HapticKind::ImpactMedium,
            }),
            Commit(GestureCommit {
                node: 21,
                kind: GestureCommitKind::TransformRelease {
                    x: v.x,
                    y: v.y,
                    scale: v.z,
                    vx: velocity[0],
                    vy: velocity[1],
                    vscale: v.w,
                },
            }),
            Commit(GestureCommit {
                node: 18,
                kind: GestureCommitKind::ReorderDrop(Box::new(
                    exact_motion::gesture::ReorderDropCommit {
                        item_key: "é🙂".into(),
                        before_key: Some("".into()),
                        from_list_id: "in".into(),
                        to_list_id: "out".into(),
                    },
                )),
            }),
        ];
        let state = s.record_events(events);
        let p = s.last_events().as_ptr();
        #[cfg(adapted)]
        let projection: Vec<_> = (0..s.last_events().len())
            .map(|i| project_event(s.pending_commits.0.get_mut(), i as u32))
            .collect();
        #[cfg(adapted)]
        let actual = projection.as_slice();
        #[cfg(not(adapted))]
        let actual = s.last_events();
        let [Lifecycle {
            program_id: ProgramId(45),
            node: 0,
            property: Property::Translate,
            kind: GestureEventKind::Ended,
            committed_target: Some(a),
            committed: true,
            velocity: u,
        }, Present {
            program_id: ProgramId(27),
            node: u64::MAX,
            property: Property::Scale,
            value: b,
        }, Haptic(h), Commit(c), Commit(d)] = actual
        else {
            panic!("lost event")
        };
        assert_eq!(s.last_events().as_ptr(), p);
        let GestureCommitKind::TransformRelease {
            x,
            y,
            scale,
            vx,
            vy,
            vscale,
        } = &c.kind
        else {
            panic!("lost numeric payload")
        };
        let GestureCommitKind::ReorderDrop(r) = &d.kind else {
            panic!("lost string payload")
        };
        assert_eq!((h.node, h.kind as u32, c.node, d.node), (47, 2, 21, 18));
        assert_eq!(
            (
                &*r.item_key,
                r.before_key.as_deref(),
                &*r.from_list_id,
                &*r.to_list_id
            ),
            ("é🙂", Some(""), "in", "out")
        );
        println!(
            "event {state} {} {} {:?}",
            a.oklab,
            b.oklab,
            [
                a.x, a.y, a.z, a.w, u[0], u[1], b.x, b.y, b.z, b.w, *x, *y, *scale, *vx, *vy,
                *vscale
            ]
            .map(bits)
        );
        s.record_events(vec![]);
        assert!(s.last_events().is_empty());
        assert_eq!(s.take_commits().len(), 2);
    }
    let special = [
        0.,
        -0.,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -f64::from_bits(1),
    ];
    for x in special {
        for i in 0..6 {
            let mut f = [1., 2., 3., 4., 5., 6.];
            f[i] = x;
            check_event(
                &mut AppleGestureSession::new(),
                Value {
                    x: f[0],
                    y: f[1],
                    z: f[2],
                    w: f[3],
                    oklab: i % 2 == 0,
                },
                [f[4], f[5]],
            );
        }
        for i in 0..9 {
            let mut g = [1.; 9];
            g[i] = x;
            let view = reorder_viewport(query, g.as_mut_ptr().cast(), 7);
            println!(
                "port {i} {:?}",
                view.map(|v| [
                    v.origin[0],
                    v.origin[1],
                    v.size[0],
                    v.size[1],
                    v.offset,
                    v.maximum,
                    v.extent,
                    v.document_x,
                    v.top_clip
                ]
                .map(bits))
            );
        }
        for i in 0..5 {
            let mut a = [0.; 5];
            a[i] = x;
            let mut s = AppleGestureSession::new();
            let p = (&raw mut s).cast();
            unsafe {
                let z =
                    exact_gesture_step_pointer(p, 1, 0, a[0], a[1], a[2], a[3], a[4], null(), 0);
                let q = exact_gesture_reorder_step_pointer(
                    p,
                    2,
                    0,
                    a[0],
                    a[1],
                    a[2],
                    null(),
                    0,
                    null_mut(),
                    None,
                );
                println!("pointer {i} {z} {q} {}", bits(s.engine.now()));
            }
        }
        for i in 0..3 {
            let mut a = [1.; 3];
            a[i] = x;
            let mut s = AppleGestureSession::new();
            let p = (&raw mut s).cast();
            let ok = unsafe { exact_gesture_observe_style(p, 8, 0, a[0], a[1], a[2]) };
            let mut vals = [0.; 6];
            let active = unsafe { exact_gesture_sample_transform(p, 8, 0., vals.as_mut_ptr()) };
            println!(
                "style {i} {ok} {active} {:?} {}",
                vals.map(bits),
                bits(s.engine.now())
            );
        }
        unsafe {
            let mut s = AppleGestureSession::new();
            let p = (&raw mut s).cast();
            let mut v = [0.; 9];
            let mut n = [0; 4];
            let mut g = [1.; 9];
            let active = exact_gesture_sample_transform(p, 8, x, v.as_mut_ptr());
            print!("t0 {} ", bits(s.engine.now()));
            let state = exact_gesture_advance(p, x);
            print!("t1 {} ", bits(s.engine.now()));
            let lifted = exact_gesture_reorder_lifted(p, x, n.as_mut_ptr(), v.as_mut_ptr());
            print!("t2 {} ", bits(s.engine.now()));
            let siblings = exact_gesture_reorder_sibling_offsets(p, x, null_mut(), None);
            print!("t3 {} ", bits(s.engine.now()));
            let action = exact_gesture_reorder_step_action(p, 8, 0, 1, x);
            let fresh =
                exact_gesture_reorder_refresh(p, x, u64::MAX, g.as_mut_ptr().cast(), Some(query));
            print!("t4 {} ", bits(s.engine.now()));
            exact_gesture_reorder_cancel(p, x);
            print!("t5 {} ", bits(s.engine.now()));
            exact_gesture_reorder_reject_hold(p, x);
            println!(
                "clock {active} {state} {lifted} {siblings} {action} {fresh} {:?} {}",
                v.map(bits),
                bits(s.engine.now())
            );
        }
    }
    for y in [
        0.,
        -0.,
        f32::NEG_INFINITY,
        f32::INFINITY,
        f32::NAN,
        f32::from_bits(1),
        -f32::from_bits(1),
    ] {
        for i in 0..3 {
            let mut rows = [crate::ExactReorderRow {
                node: 1,
                role: 0,
                parent_list: 0,
                row_node: 0,
                flags: 0,
                index: 1,
                id_len: 1,
                row_y: 1.,
                row_height: 1.,
            }; 2];
            rows[1].node = 2;
            rows[1].role = 1;
            rows[1].parent_list = 1;
            rows[1].row_node = 2;
            match i {
                0 => rows[0].row_y = y,
                1 => rows[1].row_y = y,
                _ => rows[1].row_height = y,
            }
            let mut g = [1.; 9];
            for t in special {
                let mut s = AppleGestureSession::new();
                let ok = unsafe {
                    exact_gesture_reorder_sync_snapshot(
                        (&raw mut s).cast(),
                        rows.as_ptr().cast(),
                        Some(visit),
                        t,
                        g.as_mut_ptr().cast(),
                        Some(query),
                        None,
                    )
                };
                println!(
                    "row {i} {ok} {} {}",
                    s.runtime.reorder().has_lists(),
                    bits(s.engine.now())
                );
            }
        }
    }
}

#[cfg(adapted)]
fn project_event(owner: &mut host::Session, index: u32) -> GestureProgramEvent {
    use GestureProgramEvent::*;
    let mut f = [0u64; 14];
    let bytes = owner.read_event(0, index, &mut f, &mut []).unwrap();
    let mut pool = vec![0; usize::try_from(bytes).unwrap()];
    if !pool.is_empty() {
        assert_eq!(
            owner.read_event(0, index, &mut f, &mut pool).unwrap(),
            bytes
        );
    }
    let node = f[1];
    let program_id = ProgramId(f[2] as u32);
    let property = Property::ALL[f[3] as usize];
    let [x, y, z, w, vx, vy] = std::array::from_fn(|i| f64::from_bits(f[8 + i]));
    let value = Value {
        x,
        y,
        z,
        w,
        oklab: f[6] != 0,
    };
    match f[0] {
        0..=3 => Lifecycle {
            program_id,
            node,
            property,
            kind: [
                GestureEventKind::Began,
                GestureEventKind::Changed,
                GestureEventKind::Ended,
                GestureEventKind::Cancelled,
            ][f[0] as usize],
            committed_target: (f[4] != 0).then_some(value),
            committed: f[5] != 0,
            velocity: [vx, vy],
        },
        4 => Present {
            program_id,
            node,
            property,
            value,
        },
        5 => Haptic(HapticCue {
            node,
            kind: [
                HapticKind::Selection,
                HapticKind::ImpactLight,
                HapticKind::ImpactMedium,
                HapticKind::Commit,
            ][f[7] as usize],
        }),
        6 => Commit(
            CommitStorage {
                node,
                words: f[7..].try_into().unwrap(),
                pool,
            }
            .project(),
        ),
        _ => unreachable!(),
    }
}
