// Additional end-to-end comparisons over the public API. The root
// harness already checks scalar admissions and the original fixtures.
fn live() {
    use exact_plan::{TypeKind, Value as V, builder::PlanBuilder};
    let mut b = PlanBuilder::new(0, 0);
    let text = b.primitive(TypeKind::String);
    let number = b.primitive(TypeKind::Number);
    let opt = b.option(text);
    let item = b.record("Item", &[("雪", opt), ("v", number)]);
    let list = b.list(item);
    let tree = b.record("Tree", &[("items", list)]);
    let plan = b.plan();
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..Default::default()
    })
    .unwrap();
    let first = V::Option(Some(std::rc::Rc::new(V::str("a\0雪"))));
    let full = V::record(vec![first.clone(), V::Number(-0.0)]);
    for tail in [
        full.clone(),
        V::record(vec![V::Option(None), V::Number(3.0), V::Unit]),
        V::record(vec![first.clone()]),
        V::record(vec![first.clone(), V::Bool(true)]),
        V::record(vec![]),
        V::Unit,
    ] {
        let values = V::list(vec![full.clone(), tail]);
        let raw = V::list(vec![V::str("prior"), V::record(vec![values])]).to_bytes();
        let base = vm.roots.handles.len();
        let got = wire::decode_call_args_to_js(&mut vm, plan, &[text, tree], &raw)
            .and_then(|v| wire::encode_js_result_to_plan_bytes(&mut vm, plan, v[1], tree));
        assert_eq!(base, vm.roots.handles.len());
        println!("wire {got:?}");
    }
    let store = Arc::new(SurfaceStore::new());
    let logs = Mutex::new(Vec::new());
    surface_js::install_surface_tui_api(&mut vm, store, Arc::new(|| {})).unwrap();
    script(
        &mut vm,
        r#"
        globalThis.calls = 0;
        globalThis.panel = tui.surface("雪");
        globalThis.added = false;
        panel.onResize(() => {
            globalThis.calls = calls * 10 + 1;
            if (!added) {
                globalThis.added = true;
                globalThis.cancel();
                panel.onResize(() => { globalThis.calls = calls * 10 + 4; });
            }
        });
        globalThis.cancel = panel.onResize(() => { globalThis.calls = calls * 10 + 2; });
        panel.onResize(() => { globalThis.calls = calls * 10 + 3; throw "listener"; });
    "#,
    );
    let base = vm.roots.handles.len();
    let events = [
        ("missing".into(), Default::default()),
        ("雪".into(), Default::default()),
    ];
    for step in 0..3 {
        if step == 2 {
            surface_js::dispose_surface_listeners_for_gen(&mut vm, 0);
        }
        surface_js::dispatch_surfaces_changed(&mut vm, &events, &logs);
        assert_eq!(vm.roots.handles.len(), base);
        let calls = vm.get_global("calls").as_f64().unwrap();
        println!("callback {calls} {:?}", logs.lock().unwrap());
    }
    surface_js::clear_surface_tui_api();
    surface_js::dispatch_surfaces_changed(&mut vm, &events, &logs);
    assert_eq!(base, vm.roots.handles.len());
}
