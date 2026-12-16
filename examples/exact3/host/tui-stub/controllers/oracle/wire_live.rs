// Recheck the complete diagnostics and root counts beyond the outcome
// tags in the scalar replay. These assertions run in both packages.
fn wire_live() {
    use exact_plan::{TypeKind, Value as V, builder::PlanBuilder};
    let mut b = PlanBuilder::new(0, 0);
    let num = b.primitive(TypeKind::Number);
    let string = b.primitive(TypeKind::String);
    let nums = b.list(num);
    let object = b.record("Main", &[("field", nums)]);
    let plan = b.plan();
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..Default::default()
    })
    .unwrap();
    let full = V::list(vec![
        V::Number(-0.0),
        V::Bool(true),
        V::str("a\nβ"),
        V::Option(Some(std::rc::Rc::new(V::Unit))),
        V::record(vec![]),
    ]);
    let raw = V::list(vec![V::str("held"), full.clone()]).to_bytes();
    let saved = vm.roots.handles.len();
    let msg = wire::decode_call_args_to_js(&mut vm, plan, &[string, num], &raw).unwrap_err();
    assert_eq!(
        msg,
        format!("plan arg type mismatch: expected Number, got {full:?}")
    );
    assert_eq!(vm.roots.handles.len(), saved);
    for bytes in [&[][..], &[0][..], &[0xff][..], &[2, 1, 0, 0, 0, 0xff][..]] {
        let mut reader = exact_plan::bytes::Reader::new(bytes);
        let err = V::decode(&mut reader).unwrap_err();
        assert_eq!(
            wire::decode_call_args_to_js(&mut vm, plan, &[num], bytes).unwrap_err(),
            format!("decode call args: {err:?}")
        );
    }
    assert_eq!(
        wire::decode_call_args_to_js(&mut vm, plan, &[num], &raw).unwrap_err(),
        "expected 1 argument(s), got 2"
    );
    let empty = V::list(vec![]).to_bytes();
    assert!(
        wire::decode_call_args_to_js(&mut vm, plan, &[], &empty)
            .unwrap()
            .is_empty()
    );
    let args = V::list(vec![V::str("A"), V::Number(5.5)]).to_bytes();
    let result = wire::decode_call_args_to_js(&mut vm, plan, &[string, num], &args).unwrap();
    assert_eq!(result.len(), 2);
    assert_eq!(result[1].as_f64(), Some(5.5));
    assert_eq!(vm.roots.handles.len(), saved);
    // Cross a wire page inside a UTF-8 scalar and compare the entire
    // reply through both the scalar and the paged session adapters.
    let wide = V::str(&("a".repeat(65535) + "雪\0")).to_bytes();
    let js = wire::decode_call_args_to_js(&mut vm, plan, &[string], &wide).unwrap();
    let round_trip = wire::encode_js_result_to_plan_bytes(&mut vm, plan, js[0], string).unwrap();
    assert_eq!(round_trip, wide);
    assert_eq!(vm.roots.handles.len(), saved);
    // A single string returns zero on success. A list must request the
    // next piece first. Read its second field after the page boundary.
    let pair = V::list(vec![V::str(&("a".repeat(65535) + "雪\0")), V::Number(7.5)]).to_bytes();
    let js = wire::decode_call_args_to_js(&mut vm, plan, &[string, num], &pair).unwrap();
    assert_eq!(js[1].as_f64(), Some(7.5));
    let first = wire::encode_js_result_to_plan_bytes(&mut vm, plan, js[0], string).unwrap();
    assert_eq!(first, wide);
    assert_eq!(vm.roots.handles.len(), saved);
    let (tx, _) = mpsc::channel();
    reload::install_hot_reload_api(&mut vm, true, tx, Arc::new(|| {}), Arc::default()).unwrap();
    script(&mut vm, "globalThis.badWire = { field: [1, null] };");
    let obj = vm.get_global("badWire");
    let saved = vm.roots.handles.len();
    assert_eq!(
        wire::encode_js_result_to_plan_bytes(&mut vm, plan, obj, object).unwrap_err(),
        ".field: [1]: expected number, got null"
    );
    assert_eq!(vm.roots.handles.len(), saved);
    reload::clear_hot_reload_api();
}
