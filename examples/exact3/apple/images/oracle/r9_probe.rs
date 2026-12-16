// Extra calls needed by the per-entry controls. Reuse the original field
// fixture, including its engine and the construction it actually issued.
#[test]
fn audit_entry_paths() {
    extern "C" {
        fn exact_images_clock_shown_run_shown(raw: *mut c_void, ran: *mut bool) -> bool;
    }
    unsafe {
        let (mut s, _, t, shown) = field(SOURCE);
        let raw = (&mut s as *mut FieldSession).cast();
        let mut q = false;
        let b = b"hello";
        let ok = selected::exact_images_text(raw, &t, &shown, b.as_ptr(), b.len(), &mut q);
        println!("OBS extra text {ok} {q}");
        let mut ran = false;
        let ok = exact_images_clock_shown_run_shown(raw, &mut ran);
        println!("OBS extra ran {ok} {ran}");
        let (mut s, _, t, shown) = field(SOURCE);
        let raw = (&mut s as *mut FieldSession).cast();
        println!(
            "OBS extra sizes {}",
            selected::exact_images_sizes(raw, ptr::null(), 0, ptr::null(), 0)
        );
        let mut queued = false;
        selected::exact_images_text(raw, &t, &shown, b.as_ptr(), b.len(), &mut queued);
        println!(
            "OBS extra drain {:?} {}",
            selected::drain_input(raw),
            s.pending.len()
        );
        println!(
            "OBS extra alert {:?}",
            selected::deliver_alert(raw, t, shown)
        );
        let (mut s, _, t, shown) = field(SOURCE);
        let raw = (&mut s as *mut FieldSession).cast();
        println!(
            "OBS extra scroll {}",
            selected::scroll(raw, 7, &t, 0., 4., false)
        );
        let e = &mut s.base.engine().unwrap().engine;
        println!(
            "OBS extra target {:?}",
            s.images.scroll_target::<false>(e, t)
        );
        println!(
            "OBS extra projection {:?}",
            s.images.project_live(e).map(|v| v.is_some())
        );
        println!("OBS extra take {:?}", s.images.take(e).map(|v| v.is_some()));
        println!(
            "OBS extra dispatch {:?}",
            s.images
                .dispatch_shown(e, shown, t, Event::Press { node: t.node }, false)
        );
        let plan = contract::compile(SOURCE).unwrap().encode();
        let owner = resident_image_session(7, || {
            exact_apple_session::core_engine(&plan, 7, Box::new(Measured), DEFAULT_VIEWPORT)
        })
        .unwrap();
        selected::exact_images_free(owner);
    }
}
