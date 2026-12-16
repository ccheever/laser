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
    let key = "x".repeat(65535) + "雪";
    let mut params = vec![number; 65537];
    params[65536] = text;
    b.source(&key, &params, number);
    b.source(&key, &[], text);
    let plan = b.plan();
    assert_eq!(wire::source_signature(plan, &key), Some((params, number)));
    assert!(wire::source_signature(plan, &("x".repeat(65535) + "雷")).is_none());
    assert!(wire::source_signature(plan, &key[..65535]).is_none());
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..Default::default()
    })
    .unwrap();
    #[cfg(all(unix, target_pointer_width = "64"))]
    wide_loan(&mut vm, plan, number);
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
    for n in [65530, 65531, 65532, 131072] {
        let s = "x".repeat(n) + "雪";
        let raw = V::str(&s).to_bytes();
        let js = wire::decode_call_args_to_js(&mut vm, plan, &[text], &raw).unwrap();
        let bytes = wire::encode_js_result_to_plan_bytes(&mut vm, plan, js[0], text).unwrap();
        assert_eq!(bytes, raw);
        let inner = V::record(vec![
            V::Option(Some(std::rc::Rc::new(V::str(&s)))),
            V::Number(-0.0),
        ]);
        let record = V::record(vec![V::list(vec![inner.clone(), inner])]);
        let raw = V::list(vec![record.clone(), V::str("after")]).to_bytes();
        let js = wire::decode_call_args_to_js(&mut vm, plan, &[tree, text], &raw).unwrap();
        assert_eq!(
            wire::encode_js_result_to_plan_bytes(&mut vm, plan, js[0], tree).unwrap(),
            record.to_bytes()
        );
        let mut bad = V::record(vec![V::list(vec![
            V::Option(Some(std::rc::Rc::new(V::str("雪")))),
            V::Bool(true),
        ])])
        .to_bytes();
        bad.resize(n + 64, 0);
        let err = wire::decode_call_args_to_js(&mut vm, plan, &[number], &bad).unwrap_err();
        println!("wire pages {} {err}", bytes.len());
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
    let invalid = "z".repeat(65535) + "雪";
    script(
        &mut vm,
        &format!(
            "globalThis.problem='';try{{panel.presentPixels(1,1,new Uint8Array(3),{{mode:'{invalid}'}})}}catch(e){{globalThis.problem=e.message}}"
        ),
    );
    let problem = vm.get_global("problem");
    let message = ibex_vm::coerce::to_string_val(&mut vm, problem).unwrap();
    assert_eq!(message, format!("invalid raster mode `{invalid}`"));
    lifetime(&mut vm);
    script(&mut vm, "panel.presentPixels(1,1,new Uint8Array(65537));");
    surface_js::clear_surface_tui_api();
    surface_js::dispatch_surfaces_changed(&mut vm, &events, &logs);
    assert_eq!(base, vm.roots.handles.len());
}

// A read-only mapping gives both implementations the same first value
// (Number(0)) and ignored suffix without touching four GiB of pages.
#[cfg(all(unix, target_pointer_width = "64"))]
fn wide_loan(vm: &mut Vm, plan: &exact_plan::Plan, number: exact_plan::TypesId) {
    let n = 1usize << 32;
    unsafe {
        let p = libc::mmap(
            std::ptr::null_mut(),
            n + 1,
            libc::PROT_READ,
            libc::MAP_PRIVATE | libc::MAP_ANON,
            -1,
            0,
        );
        assert_ne!(p, libc::MAP_FAILED);
        let raw = std::slice::from_raw_parts(p.cast::<u8>(), n + 1);
        for end in [n - 1, n, n + 1] {
            // The mapping is zero-filled, so this is also a valid NUL key.
            let key = std::str::from_utf8_unchecked(&raw[..end]);
            assert!(wire::source_signature(plan, key).is_none());
            let got = wire::decode_call_args_to_js(vm, plan, &[number], &raw[..end]).unwrap();
            assert_eq!(got[0].as_f64(), Some(0.0));
            println!("wire loan {end} {:?}", got[0].as_f64());
        }
        assert_eq!(libc::munmap(p, n + 1), 0);
    }
}

fn lifetime(vm: &mut Vm) {
    use surface_js::ledger::counts;
    assert_eq!(counts(), (0, 0));
    let name = "雪".repeat(22000);
    script(vm, &format!("globalThis.longPanel=tui.surface('{name}');"));
    surface_js::set_surface_reload_state(42, false);
    script(vm, "globalThis.off=longPanel.onResize(()=>{});");
    assert_eq!(counts(), (1, name.len()));
    script(vm, "off(); off();");
    assert_eq!(counts(), (1, name.len()));
    surface_js::set_surface_reload_state(43, false);
    script(vm, "for(let i=0;i<32;i++){panel.onResize(()=>{})();}");
    println!("callback retained {:?}", counts());
    assert_eq!(counts(), (33, name.len() + 96));
    surface_js::dispose_surface_listeners_for_gen(vm, 42);
    println!("callback retire 42 {:?}", counts());
    assert_eq!(counts(), (32, 96));
    surface_js::dispose_surface_listeners_for_gen(vm, 43);
    println!("callback retire 43 {:?}", counts());
    assert_eq!(counts(), (0, 0));
}
