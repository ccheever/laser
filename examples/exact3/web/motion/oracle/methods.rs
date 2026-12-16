// Appended only to the generated control bindings. The binding records
// completed K operations after checking the native status and size reply.
thread_local! {
    static COMPLETED: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[test]
fn wm_methods() {
    macro_rules! call {
        ($name:ident, $op:literal, $expr:expr) => {{
            COMPLETED.with(|v| v.borrow_mut().clear());
            let answer = $expr;
            COMPLETED.with(|v| {
                assert_eq!(
                    &v.borrow()[..],
                    &[$op],
                    "missing or wrong K operation for {}",
                    stringify!($name)
                )
            });
            println!("completed {} {}", stringify!($name), $op);
            answer
        }};
    }
    let mut m = call!(new, 0, Motion::new());
    let t = "translate 100ms, scale 100ms";
    let v = [0., 0., 0., 0., 1., 0., 1.];
    assert!(call!(transitions, 1, m.transitions(42, t)));
    call!(observe, 2, m.observe(42, v, None, 0.)).unwrap();
    call!(
        observe_with_cause,
        2,
        m.observe_with_cause(42, v, None, LayoutCause::Application, 0.)
    )
    .unwrap();
    call!(height, 3, m.height(42, 40., 0.)).unwrap();
    assert!(call!(retire_height, 4, m.retire_height(42)));
    call!(set_visible, 6, m.set_visible(42, false));
    assert!(!call!(is_visible, 7, m.is_visible(42)));
    call!(set_still, 8, m.set_still(true));
    assert!(call!(is_still, 9, m.is_still()));
    let (a, _) = call!(begin, 10, m.begin(42, Property::Translate, Value::ZERO, 0.))
        .unwrap()
        .unwrap();
    let point = Value::new(1., 2.);
    assert!(call!(update, 13, m.update(a, point, 0.01)).unwrap());
    assert!(call!(track, 14, m.track(a, 0.02, point)));
    let _ = call!(measured, 15, m.measured(a, 0.02));
    assert_eq!(call!(held, 17, m.held(a)), Some((42, Property::Translate)));
    assert!(call!(live, 17, m.live(a)));
    assert!(call!(end, 16, m.end(a, None, 0.03)).unwrap());
    let (b, _, _) = call!(begin_pair, 11, m.begin_pair(42, [0., 0., 1.], 0.04))
        .unwrap()
        .unwrap();
    assert!(call!(update_pair, 12, m.update_pair(b, [3., 4., 1.], 0.05)).unwrap());
    call!(lower, 18, m.lower(0.06, &mut Vec::new())).unwrap();
    let _ = call!(settle_time, 19, m.settle_time());
    call!(pan_sample, 20, m.pan_sample(7, true, 0., 0., 0.));
    assert_eq!(call!(pan_release, 21, m.pan_release(7, 1.)).x, 0.);
    let p = GestureProgram::default_swipe(44, CommitDirection::Positive);
    let id = call!(register_gesture_program, 30, m.register_gesture_program(p)).unwrap();
    call!(register_gesture_dsl, 31, m.register_gesture_dsl(43, "tap")).unwrap();
    let _ = call!(gesture_touch_action, 32, m.gesture_touch_action(43));
    let down = PointerSample::new(1, PointerPhase::Down, 10., 10., 0.1);
    call!(gesture_pointer, 33, m.gesture_pointer(down, &[43])).unwrap();
    call!(gesture_advance, 34, m.gesture_advance(0.11)).unwrap();
    let _ = call!(gesture_next_deadline, 35, m.gesture_next_deadline());
    call!(remove_gesture_program, 36, m.remove_gesture_program(id));
    call!(gesture_cancel_node, 37, m.gesture_cancel_node(43));
    call!(remove, 5, m.remove(42));
    let _ = call!(default, 0, Motion::default());
}
