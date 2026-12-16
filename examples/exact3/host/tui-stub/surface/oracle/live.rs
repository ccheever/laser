// The same script runs against the untouched library and the K adapter.
fn surface_lifetime() {
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..Default::default()
    })
    .unwrap();
    let logs = Mutex::new(Vec::new());
    let store = Arc::new(SurfaceStore::new());
    surface_js::clear_surface_tui_api();
    surface_js::dispatch_capabilities_changed(&mut vm, Default::default(), &logs);
    surface_js::install_surface_tui_api(&mut vm, store.clone(), Arc::new(|| {})).unwrap();
    script(&mut vm, "tui.sentinel = 11;");
    surface_js::install_surface_tui_api(&mut vm, store, Arc::new(|| {})).unwrap();
    surface_js::set_surface_reload_state(0xffff_ffff_0000_0002, false);
    script(
        &mut vm,
        r#"
        globalThis.tally = tui.sentinel;
        globalThis.s = tui.surface("β");
        globalThis.dropOne = s.onResize(() => { throw "removed"; });
        dropOne(); dropOne();
        s.onResize(() => { throw "logged"; });
        s.onResize(() => {
            globalThis.tally = tally*10+1;
            s.onResize(() => { globalThis.tally = tally*10+2; });
        });
        s.onFramePresented(() => { globalThis.tally = tally*10+3; });
        tui.onCapabilitiesChange(() => { globalThis.tally = tally*10+4; });
    "#,
    );
    let resize = [
        ("absent".into(), Default::default()),
        ("β".into(), Default::default()),
    ];
    surface_js::dispatch_surfaces_changed(&mut vm, &resize, &logs);
    assert_eq!(vm.get_global("tally").as_f64(), Some(111.0));
    surface_js::dispatch_surfaces_changed(&mut vm, &resize, &logs);
    surface_js::dispatch_surfaces_presented(&mut vm, &[("β".into(), Default::default())], &logs);
    surface_js::dispatch_capabilities_changed(&mut vm, Default::default(), &logs);
    surface_js::dispose_surface_listeners_for_gen(&mut vm, 0xffff_ffff_0000_0002);
    surface_js::dispatch_surfaces_changed(&mut vm, &resize, &logs);
    surface_js::dispatch_capabilities_changed(&mut vm, Default::default(), &logs);
    assert_eq!(vm.get_global("tally").as_f64(), Some(1111234.0));
    let log = logs.into_inner().unwrap();
    assert_eq!(log.len(), 2);
    assert!(log.iter().all(|(error, line)| *error
        && line.starts_with("surface listener error:\n")
        && line.ends_with('\n')));
    surface_js::clear_surface_tui_api();
}
