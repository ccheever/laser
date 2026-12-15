// Compiled inside a disposable copy of the native field fixture in each arm.
#[test]
fn audit_image_entries() {
    use exact_core_scene::{MeasureParagraph, MeasureRun, NativeEvent};
    unsafe extern "C" fn measure(_: *const u8, _: usize, size: f32, _: f32, out: *mut Metrics) {
        *out = Metrics::new(size, size, size);
    }
    unsafe extern "C" fn styled(
        _: *const MeasureRun,
        _: usize,
        _: *const MeasureParagraph,
        _: *const u8,
        _: usize,
        _: f32,
        out: *mut Metrics,
    ) {
        *out = Metrics::new(12., 12., 12.);
    }
    extern "C" {
        fn exact_images_clock_shown_acknowledge_dialogs(
            raw: *mut c_void,
            ack: *const Acknowledgement,
            context: *mut c_void,
            receive: extern "C" fn(*mut c_void, u32, bool),
        ) -> bool;
        fn exact_images_clock_shown_set_presented_dialogs(
            raw: *mut c_void,
            nodes: *const u32,
            count: usize,
        );
    }
    extern "C" fn received(context: *mut c_void, node: u32, modal: bool) {
        unsafe { (*context.cast::<Vec<(u32, bool)>>()).push((node, modal)) }
    }

    for (kind, value) in [
        (NativeEvent::Key, "x\nKeyX\nfalse\nfalse"),
        (NativeEvent::HoverEnter, ""),
    ] {
        let (mut s, _, t, shown) = field(SOURCE);
        let engine = &mut s.base.engine().unwrap().engine;
        engine.install_key_receiver();
        engine.install_hover_receiver();
        let mut queued = false;
        let raw = (&mut s as *mut FieldSession).cast();
        let ok = unsafe {
            selected::exact_images_native(
                raw,
                &t,
                &shown,
                kind as u32,
                0,
                value.as_ptr(),
                value.len(),
                &mut queued,
            )
        };
        println!(
            "OBS native {} {ok} {queued} {}",
            kind as u32,
            s.pending.len()
        );
    }
    for tag in 0..5 {
        let (mut s, _, mut t, shown) = field(SOURCE);
        let raw = (&mut s as *mut FieldSession).cast();
        let mut queued = true;
        if tag == 4 {
            t.generation += 1;
        }
        unsafe {
            let bytes: &[u8] = if tag == 3 { &[255] } else { b"hello" };
            let ok = if tag == 0 {
                exact_images_clock_shown_submit(raw, &t, &shown, &mut queued)
            } else {
                exact_images_clock_shown_text_with_capture(
                    raw,
                    &t,
                    &shown,
                    bytes.as_ptr(),
                    bytes.len(),
                    tag == 2,
                    &mut queued,
                )
            };
            let pending = exact_images_clock_shown_field_edit_queued(raw, t.node, t.generation);
            let stale = exact_images_clock_shown_field_edit_queued(raw, t.node, t.generation + 1);
            let secure = matches!(s.pending.front(), Some(Pending::Shown(_, _, _, true)));
            println!(
                "OBS field {tag} {ok} {queued} {pending} {stale} {secure} {}",
                s.pending.len()
            );
        }
    }
    let plan = contract::compile(SOURCE).unwrap().encode();
    let mut n = 0;
    macro_rules! probe {
        ($factory:path,$cb:expr) => {{
            let links = exact_apple_session::links::Registry::core().into_raw();
            let raw = $factory(plan.as_ptr(), plan.len(), 7, 390., 844., 17., $cb, links);
            assert!(!raw.is_null());
            let rev = match n % 4 {
                0 => selected::exact_images_take(raw),
                1 => selected::exact_images_take_accessible(raw),
                2 => selected::exact_images_take_paired(raw),
                _ => selected::exact_images_take_accessible_paired(raw),
            };
            assert!(!rev.is_null());
            let h = (*rev.cast::<Revision>()).header;
            let ack = Acknowledgement::new(h.session, h.revision, h.generation);
            let consumer = snapshot::exact_snapshot_create();
            assert!(snapshot::exact_snapshot_apply(consumer, rev));
            let mut size = 0;
            let mut seen = Vec::new();
            for node in &(*rev.cast::<Revision>()).nodes {
                let data = exact_images_snapshot_source(consumer, node.node, &mut size);
                if size > 0 {
                    seen.push(slice::from_raw_parts(data, size).to_vec());
                }
            }
            snapshot::exact_snapshot_free(consumer);
            let mut delivered = Vec::<(u32, bool)>::new();
            let ok = if (4..8).contains(&n) {
                let ok = exact_images_clock_shown_acknowledge_dialogs(
                    raw,
                    &ack,
                    (&mut delivered as *mut Vec<_>).cast(),
                    received,
                );
                exact_images_clock_shown_set_presented_dialogs(raw, ptr::null(), 0);
                ok
            } else if n % 2 == 0 {
                selected::exact_images_refuse(raw, &ack)
            } else {
                selected::exact_images_acknowledge(raw, &ack)
            };
            println!("OBS create {n} {ok} {} {seen:?} {delivered:?}", h.revision);
            revision::exact_revision_release(rev);
            selected::exact_images_free(raw);
            n += 1;
        }};
    }
    unsafe {
        probe!(selected::exact_images_create, Some(measure));
        probe!(selected::exact_images_create_inputs, Some(measure));
        probe!(selected::exact_images_create_styled, styled);
        probe!(selected::exact_images_create_styled_inputs, styled);
        probe!(selected::create_dialogs, Some(measure));
        probe!(selected::create_inputs_dialogs, Some(measure));
        probe!(selected::create_styled_dialogs, styled);
        probe!(selected::create_styled_inputs_dialogs, styled);
        probe!(back_guards::create, Some(measure));
        probe!(back_guards::create_inputs, Some(measure));
        probe!(back_guards::create_styled, styled);
        probe!(back_guards::create_styled_inputs, styled);
    }
    assert_eq!(n, 12);
}
