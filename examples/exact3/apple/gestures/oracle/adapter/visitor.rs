struct Loan<'a>(&'a mut [u64; 6]);
impl Loan<'_> {
    fn call<T>(&mut self, op: u32, id: u64, len: u32, f: impl FnOnce() -> T) -> T {
        let ticket = apple_gesture_request(self.0, op, id, len).unwrap();
        assert_ne!(ticket, 0);
        let answer = f();
        let [session, generation, ..] = *self.0;
        assert_eq!(
            apple_gesture_complete(self.0, op, session, generation, ticket, 0).unwrap(),
            0
        );
        answer
    }
    fn port(
        &mut self,
        f: ExactReorderListQuery,
        ctx: *mut c_void,
        id: u64,
    ) -> Option<ReorderViewport> {
        let mut g = [0.; 9];
        let ok = self.call(311, id, 9, || f(ctx, id as u32, g.as_mut_ptr()));
        apple_gesture_viewport(ok, &g)
            .unwrap()
            .then(|| ReorderViewport {
                origin: [g[0], g[1]],
                size: [g[2], g[3]],
                offset: g[4],
                maximum: g[5],
                extent: g[6],
                document_x: g[7],
                top_clip: g[8],
            })
    }
}

unsafe extern "C" fn collect(
    ctx: *mut c_void,
    row: *const crate::ExactReorderRow,
    s: *const u8,
    n: usize,
) {
    let (Some(v), Some(r)) = (ctx.cast::<host::Session>().as_mut(), row.as_ref()) else {
        return;
    };
    let bytes = loan(s, n).unwrap_or_default();
    // A false answer discards an invalid UTF-8 loan.
    let _accepted = v
        .collect_row(
            0,
            &[
                r.node,
                r.role,
                r.parent_list,
                r.row_node,
                r.flags,
                r.index,
                r.id_len,
                r.row_y.to_bits(),
                r.row_height.to_bits(),
            ],
            bytes,
        )
        .unwrap();
}

#[no_mangle]
pub unsafe extern "C" fn exact_gesture_reorder_sync_snapshot(
    p: *mut c_void,
    snap: *const c_void,
    visit: Option<crate::ExactReorderVisit>,
    t: f64,
    ctx: *mut c_void,
    query: Option<ExactReorderListQuery>,
    emit: Option<ExactReorderHandleEmit>,
) -> bool {
    let (Some(a), Some(visit), Some(query)) = (session(p), visit, query) else {
        return false;
    };
    if snap.is_null() {
        return false;
    }
    let store = a.pending_commits.0.get_mut();
    let mut host = Loan(&mut a.request);
    host.call(apple_gesture_hook(true).unwrap(), snap as u64, 1, || {
        visit(snap, (store as *mut host::Session).cast(), Some(collect))
    });
    let mut order = vec![0; 2 * store.visit_count(0).unwrap() as usize];
    let Ok(n) = usize::try_from(
        store
            .visit_plan(0, a.runtime.reorder().has_lists(), &mut order)
            .unwrap(),
    ) else {
        assert!(store.clear_visit(0).unwrap());
        return false;
    };
    let mut lists: Vec<ReorderListDesc> = vec![];
    let mut handles = vec![];
    for op in order.chunks_exact(2).take(n) {
        let (r, text, range) = project_row(store, op[0]);
        match r.role {
            0 => {
                let port = host.port(query, ctx, r.node.into()).unwrap_or_default();
                let (id, group) = text.split_at(range as u32 as usize);
                lists.push(ReorderListDesc {
                    list_node: r.node.into(),
                    list_id: id.into(),
                    group: (!group.is_empty()).then(|| group.into()),
                    document_x: port.document_x,
                    top_clip: port.top_clip,
                    first_y: r.row_y.into(),
                    viewport_origin: port.origin,
                    viewport_size: port.size,
                    scroll_y: port.offset,
                    max_scroll_y: port.maximum,
                    content_extent: port.extent,
                    total_count: r.index as usize,
                    slots: vec![],
                });
            }
            1 => lists[op[1] as usize].slots.push(ReorderSlot {
                row_node: r.row_node.into(),
                logical_index: r.index as usize,
                key: text,
                y: r.row_y.into(),
                height: r.row_height.into(),
            }),
            2 => {
                let disabled = apple_gesture_handle(r.flags).unwrap();
                handles.push(ReorderHandleDesc {
                    handle_node: r.node.into(),
                    row_node: r.row_node.into(),
                    list_node: r.parent_list.into(),
                    disabled,
                });
                if let Some(f) = emit {
                    host.call(312, r.node.into(), 1, || f(ctx, r.node, disabled));
                }
            }
            _ => unreachable!(),
        }
    }
    assert!(store.clear_visit(0).unwrap());
    let ev = a
        .runtime
        .reorder_mut()
        .sync_lists(lists, handles, &mut a.engine, t);
    a.record_events(ev);
    apple_gesture_touch(a.runtime.reorder().phase() as u32).unwrap()
}

#[no_mangle]
pub unsafe extern "C" fn exact_gesture_reorder_step_pointer(
    p: *mut c_void,
    id: u32,
    phase: u32,
    x: f64,
    y: f64,
    t: f64,
    h: *const u64,
    n: usize,
    ctx: *mut c_void,
    row: Option<ExactReorderListQuery>,
) -> u32 {
    let Some(a) = session(p) else { return 0 };
    let Some(hit) = loan(h, n) else { return 0 };
    let op = apple_gesture_step_pointer(phase).unwrap();
    if op == 0 {
        return 0;
    }
    let (claimed, events) = a.runtime.reorder_mut().step_pointer_root(
        id,
        PHASES[phase as usize],
        x,
        y,
        t,
        hit,
        PlatformFeel::ios().slop,
        &mut a.engine,
    );
    a.record_events(events);
    if let (301, Some(f)) = (op, row) {
        let mut host = Loan(&mut a.request);
        a.runtime
            .reorder_mut()
            .measure_armed_row(|id| host.port(f, ctx, id));
    }
    let r = a.runtime.reorder();
    apple_gesture_reorder_step_pointer(phase, r.phase() as u32, claimed, r.is_active()).unwrap()
}

#[no_mangle]
pub unsafe extern "C" fn exact_gesture_reorder_refresh(
    p: *mut c_void,
    t: f64,
    input: u64,
    ctx: *mut c_void,
    query: Option<ExactReorderListQuery>,
) -> bool {
    let (Some(a), Some(f)) = (session(p), query) else {
        return false;
    };
    let r = a.runtime.reorder_mut();
    let mut host = Loan(&mut a.request);
    let events = r.refresh_viewports(
        |id| host.port(f, ctx, id),
        apple_gesture_input_handle(input).unwrap().then_some(input),
        t,
        &mut a.engine,
    );
    match apple_gesture_reorder_refresh(events.is_some(), r.phase() as u32).unwrap() {
        1 => {
            a.record_events(events.unwrap());
            true
        }
        2 => {
            exact_gesture_reorder_cancel(p, t);
            false
        }
        _ => false,
    }
}
