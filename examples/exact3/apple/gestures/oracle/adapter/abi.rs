// The opaque handle and callback pointers never cross into K.
unsafe fn loan<'a, T>(p: *const T, n: usize) -> Option<&'a [T]> {
    if n == 0 {
        return Some(&[]);
    }
    if p.is_null() || n > u32::MAX as usize {
        return None;
    }
    Some(core::slice::from_raw_parts(p, n))
}
unsafe fn session<'a>(p: *mut c_void) -> Option<&'a mut AppleGestureSession> {
    p.cast::<AppleGestureSession>().as_mut()
}

#[no_mangle]
pub extern "C" fn exact_gesture_session_create() -> *mut c_void {
    Box::into_raw(Box::new(AppleGestureSession::new())).cast()
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_session_free(p: *mut c_void) {
    if !p.is_null() {
        drop(Box::from_raw(p.cast::<AppleGestureSession>()));
    }
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_register_dsl(
    p: *mut c_void,
    node: u64,
    s: *const u8,
    n: usize,
) -> u32 {
    let Some(a) = session(p) else { return 0 };
    let Some(text) = loan(s, n) else { return 0 };
    if !apple_gesture_register_dsl(text).unwrap() {
        return 0;
    }
    let Ok(ids) = a.register_dsl(node, std::str::from_utf8(text).unwrap()) else {
        return 0;
    };
    let programs = ids.iter().map(|id| id.0).collect::<Vec<_>>();
    let Ok(pid) = u32::try_from(apple_gesture_registration(&programs).unwrap()) else {
        return 0;
    };
    a.primary_gesture_id(ProgramId(pid)).map_or(0, |g| g.0)
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_scroll_arbitration(
    p: *mut c_void,
    id: u32,
    axes: u32,
) -> u32 {
    let all = [
        ScrollAxes::None,
        ScrollAxes::Horizontal,
        ScrollAxes::Vertical,
        ScrollAxes::Both,
    ];
    session(p).map_or(0, |a| {
        a.scroll_arbitration(
            GestureId(id),
            all[apple_gesture_axes(axes).unwrap() as usize],
        )
    })
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_step_pointer(
    p: *mut c_void,
    pointer_id: u32,
    phase: u32,
    x: f64,
    y: f64,
    time_s: f64,
    leading: f64,
    trailing: f64,
    h: *const u64,
    n: usize,
) -> u32 {
    let Some(a) = session(p) else { return 0 };
    if apple_gesture_step_pointer(phase).unwrap() == 0 {
        return 0;
    }
    let Some(hit) = loan(h, n) else { return 0 };
    a.step_pointer(
        PointerSample {
            pointer_id,
            phase: PHASES[phase as usize],
            x,
            y,
            time_s,
            edge: EdgeDistances { leading, trailing },
        },
        hit,
    )
    .unwrap_or(0)
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_advance(p: *mut c_void, t: f64) -> u32 {
    session(p).map_or(0, |a| a.advance(t).unwrap_or(0))
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_next_deadline(p: *mut c_void) -> f64 {
    let v = session(p).and_then(|a| a.next_deadline());
    apple_gesture_next_deadline(v.is_some(), v.unwrap_or_default()).unwrap()
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_detach_node(p: *mut c_void, node: u64) {
    if let Some(a) = session(p) {
        a.detach_node(node)
    }
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_sample_transform(
    p: *mut c_void,
    node: u64,
    t: f64,
    dst: *mut f64,
) -> bool {
    let Some(a) = session(p) else { return false };
    if dst.is_null() {
        return false;
    }
    let (v, active) = a.sample_transform(node, t);
    ptr::copy_nonoverlapping(v.as_ptr(), dst, 6);
    active
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_handoff_bounds(
    p: *mut c_void,
    node: u64,
    lo: *mut f64,
    hi: *mut f64,
) -> bool {
    if lo.is_null() || hi.is_null() {
        return false;
    }
    let Some((l, h)) = session(p).and_then(|a| a.handoff_bounds(node)) else {
        return false;
    };
    *lo = l;
    *hi = h;
    true
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_observe_style(
    p: *mut c_void,
    node: u64,
    prop: u32,
    x: f64,
    y: f64,
    t: f64,
) -> bool {
    let Some(a) = session(p) else { return false };
    apple_gesture_observe_style(prop, x, y).unwrap()
        && a.observe_when_idle(node, PROPS[prop as usize], Value::new(x, y), t)
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_take_haptics(
    p: *mut c_void,
    dst: *mut u32,
    cap: usize,
) -> usize {
    let Some(a) = session(p) else { return 0 };
    if dst.is_null() {
        return 0;
    }
    let cues = a.cues(u32::try_from(cap).unwrap_or(u32::MAX));
    Loan(&mut a.request).call(
        apple_gesture_hook(false).unwrap(),
        dst as u64,
        cues.len() as u32,
        || {
            for (i, c) in cues.iter().enumerate() {
                dst.add(i)
                    .write(apple_gesture_haptic_kind(c.kind as u32).unwrap());
            }
        },
    );
    cues.len()
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_take_commits(
    p: *mut c_void,
    ctx: *mut c_void,
    emit: Option<ExactGestureCommitEmit>,
) -> usize {
    let Some(a) = session(p) else { return 0 };
    let rows = a.take_commits();
    let Some(f) = emit else { return rows.len() };
    let mut n = 0;
    for c in rows {
        let text = c.format_payload();
        if apple_gesture_commit(c.wire_id(), text.len() as u64).unwrap() {
            Loan(&mut a.request).call(313, c.node, 1, || {
                f(ctx, c.node, c.wire_id(), text.as_ptr(), text.len())
            });
            n += 1;
        }
    }
    n
}

#[no_mangle]
pub unsafe extern "C" fn exact_gesture_reorder_autoscroll(
    p: *mut c_void,
    node: *mut u64,
    axis: *mut u32,
    v: *mut f64,
) -> bool {
    if node.is_null() || axis.is_null() || v.is_null() {
        return false;
    }
    let hint = session(p).and_then(|a| a.runtime.reorder().autoscroll_hint());
    let mut dst = [0; 3];
    if !apple_gesture_reorder_autoscroll(
        hint.is_some(),
        hint.as_ref().map_or(0, |h| h.list_node),
        hint.as_ref().map_or(0, |h| h.axis.into()),
        hint.as_ref().map_or(0., |h| h.velocity_dp_s),
        &mut dst,
    )
    .unwrap()
    {
        return false;
    }
    *node = dst[0];
    *axis = dst[1] as u32;
    *v = f64::from_bits(dst[2]);
    true
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_reorder_lifted(
    p: *mut c_void,
    t: f64,
    n: *mut u64,
    v: *mut f64,
) -> bool {
    let Some(a) = session(p) else { return false };
    if n.is_null() || v.is_null() {
        return false;
    }
    let ev = a.runtime.reorder_mut().advance(
        apple_gesture_observe(t, a.engine.now()).unwrap(),
        &mut a.engine,
    );
    a.record_events(ev);
    let Some(r) = a.runtime.reorder().lifted_visual(&a.engine) else {
        return false;
    };
    apple_gesture_reorder_lifted(
        r.origin_row_node,
        r.origin_list_node,
        r.hidden_row_node.is_some(),
        r.hidden_row_node.unwrap_or_default(),
        r.target_list_node,
        &r.origin_rect,
        r.dx,
        r.dy,
        r.scale,
        r.elevation,
        r.opacity,
        core::slice::from_raw_parts_mut(n, 4),
        core::slice::from_raw_parts_mut(v, 9),
    )
    .unwrap()
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_reorder_sibling_offsets(
    p: *mut c_void,
    t: f64,
    ctx: *mut c_void,
    emit: Option<ExactReorderOffsetEmit>,
) -> bool {
    let Some(a) = session(p) else { return false };
    a.frame(t);
    let r = a.runtime.reorder();
    if let Some(f) = emit {
        for id in r.active_sibling_nodes() {
            Loan(&mut a.request).call(314, id, 1, || f(ctx, id, r.sibling_offset(id, &a.engine)));
        }
    }
    apple_gesture_reorder_sibling_offsets(r.is_active(), a.engine.settle_time().is_some()).unwrap()
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_reorder_available_actions(
    p: *mut c_void,
    node: u64,
    ctx: *mut c_void,
    emit: Option<ExactReorderTargetEmit>,
) -> u32 {
    let Some(a) = session(p) else { return 0 };
    let x = a.runtime.reorder().available_actions(node);
    if let Some(f) = emit {
        for (id, s) in x.target_lists {
            Loan(&mut a.request).call(315, id, 1, || f(ctx, id, s.as_ptr(), s.len()));
        }
    }
    apple_gesture_reorder_available_actions(x.can_move_up, x.can_move_down).unwrap()
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_reorder_step_action(
    p: *mut c_void,
    node: u64,
    kind: u32,
    target: u64,
    t: f64,
) -> bool {
    let Some(a) = session(p) else { return false };
    let action = match apple_gesture_reorder_step_action(kind).unwrap() {
        330 => ReorderStepAction::MoveUp,
        331 => ReorderStepAction::MoveDown,
        332 => ReorderStepAction::MoveToList(target),
        _ => return false,
    };
    let Some(ev) = a
        .runtime
        .reorder_mut()
        .step_action(node, action, t, &mut a.engine)
    else {
        return false;
    };
    a.record_events(vec![ev]);
    true
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_reorder_cancel(p: *mut c_void, t: f64) {
    if let Some(a) = session(p) {
        a.execute(apple_gesture_reorder_cancel().unwrap(), None, &[], t, 0)
            .unwrap();
    }
}
#[no_mangle]
pub unsafe extern "C" fn exact_gesture_reorder_reject_hold(p: *mut c_void, t: f64) {
    if let Some(a) = session(p) {
        a.execute(
            apple_gesture_reorder_reject_hold().unwrap(),
            None,
            &[],
            t,
            0,
        )
        .unwrap();
    }
}
