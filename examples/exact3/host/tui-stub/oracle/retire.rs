// These checks run in both the stock package and the adapted one.
fn retirement_trace() {
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..VmConfig::default()
    })
    .unwrap();
    let (tx, rx) = mpsc::channel();
    let logs = Mutex::new(Vec::new());
    reload::install_hot_reload_api(&mut vm, true, tx, Arc::new(|| {}), Arc::default()).unwrap();
    reload::set_hot_reload_staging(&mut vm, 31, true);
    script(
        &mut vm,
        r#"
        globalThis.effects = 0;
        hot.onCommit(() => { throw 11; });
        hot.onCommit(() => { globalThis.effects = globalThis.effects*10+1; });
        hot.dispose(() => { globalThis.effects = globalThis.effects*10+4; });
        hot.dispose(() => { throw 22; });
        hot.dispose(() => { globalThis.effects = globalThis.effects*10+3; });
        let remove = hot.onStatus(() => { globalThis.effects = -50; });
        remove();
        hot.onStatus(() => { throw 33; });
        hot.onStatus((s) => { globalThis.effects = globalThis.effects*10+s.generation; });
        hot.apply();
    "#,
    );
    let WorkerReloadEvent::RequestReload { req_id } = rx.try_recv().unwrap() else {
        panic!()
    };
    reload::set_hot_reload_staging(&mut vm, 31, false);
    reload::run_on_commit_for_gen(&mut vm, 31, &logs);
    reload::run_on_commit_for_gen(&mut vm, 31, &logs);
    reload::dispatch_reload_status(
        &mut vm,
        reload::ReloadStatus {
            generation: 2,
            ..Default::default()
        },
        &logs,
    );
    reload::dispose_hot_gen(&mut vm, 31, &logs);
    reload::dispose_hot_gen(&mut vm, 31, &logs);
    reload::dispatch_reload_status(&mut vm, reload::ReloadStatus::default(), &logs);
    let result = reload::ReloadResult::default();
    reload::settle_reload_request(&mut vm, req_id, &result, &logs);
    reload::settle_reload_request(&mut vm, req_id, &result, &logs);
    assert_eq!(vm.get_global("effects").as_f64(), Some(1234.0));
    let entries = logs.into_inner().unwrap();
    assert_eq!(entries.len(), 3);
    for ((flag, text), name) in entries.iter().zip(["onCommit", "onStatus", "dispose"]) {
        assert!(
            *flag && text.starts_with(&format!("tui.hot.{name} error:\n")),
            "{text:?}"
        );
    }
    reload::clear_hot_reload_api();
    reload::cancel_staging_timers(&mut vm);
    reload::commit_staging_timers(&mut vm);
}
