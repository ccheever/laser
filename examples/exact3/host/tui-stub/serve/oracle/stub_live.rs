// Exercise the default profile without binding a socket.
fn serve_stub_live() {
    use exact_tui_stub::serve_js;
    let (wake, rx) = mpsc::channel();
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..Default::default()
    })
    .unwrap();
    let base = vm.roots.handles.len();
    assert_eq!(
        serve_js::install_serve_tui_api(&mut vm, wake.clone()).unwrap_err(),
        "globalThis.tui missing"
    );
    assert_eq!(vm.roots.handles.len(), base + 2);
    vm.pop_roots(base);
    let (tx, _) = mpsc::channel();
    reload::install_hot_reload_api(&mut vm, true, tx, Arc::new(|| {}), Arc::default()).unwrap();
    let base = vm.roots.handles.len();
    serve_js::install_serve_tui_api(&mut vm, wake).unwrap();
    assert_eq!(vm.roots.handles.len(), base);
    script(
        &mut vm,
        r#"
        globalThis.n=0;
        for (const f of [tui.serve, tui.upgradeWebSocket]) {
            try { f(); } catch (e) {
                if (e.message === 'tui.serve / tui.upgradeWebSocket require the +net stub profile (rebuild with --profile net)') globalThis.n++;
            }
        }
    "#,
    );
    assert_eq!(vm.get_global("n").as_f64(), Some(2.0));
    serve_js::set_serve_reload_state(u64::MAX, true);
    serve_js::dispose_serve_for_gen(&mut vm, u64::MAX);
    let logs = Arc::new(Mutex::new(Vec::new()));
    assert!(!serve_js::drain_serve_events(&mut vm, &logs));
    assert!(logs.lock().unwrap().is_empty() && rx.try_recv().is_err());
    serve_js::clear_serve_tui_api(&mut vm);
    reload::clear_hot_reload_api();
}
