// Compiled twice, once inside the pinned owner and once inside the adapter.
// Malformed plans deliberately exercise refusal and panic paths.
#[cfg(test)]
#[test]
fn capture_source_limits() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../apps/web-fixture/requests/resource.contract");
    let input = std::fs::read_to_string(file).unwrap();
    let mut compiled = contract::compile(&input).unwrap();
    assert_eq!(carrier(Carrier::Method), Ok(()));
    assert_eq!(carrier(Carrier::SecretHeader), Err("web refuses a source secret header. Configure auth.web as a cookie-session and send the request to a same-origin backend that adds the header"));
    let plan = Plan::new(&compiled);
    assert!(has_record(&plan));
    assert!(constant(&plan, &plan.slots[0]));
    assert!(state(&plan, &plan.slots[0]).is_ok());
    assert!(order_gates(&plan, &mut String::new(), String::new()).is_ok());
    drop(plan);

    let offset = u32::try_from(compiled.code.len()).unwrap();
    compiled.code.to_mut().push(255);
    compiled.slots[0].init.offset = offset;
    compiled.slots[0].init.len = 1;
    let plan = Plan::new(&compiled);
    assert!(!constant(&plan, &plan.slots[0]));
    assert_eq!(
        state(&plan, &plan.slots[0]).unwrap_err(),
        "source state initializer instruction: DecodeError { pc: 0 }"
    );
    drop(plan);

    let mut compiled = contract::compile(&input).unwrap();
    let index = compiled.resources[0].args.start as usize;
    compiled.args[index].expr.offset = u32::try_from(compiled.code.len()).unwrap();
    compiled.args[index].expr.len = 5;
    compiled
        .code
        .to_mut()
        .extend([exact_plan::Opcode::LoadResource as u8, 0, 0, 0, 0]);
    let plan = Plan::new(&compiled);
    assert_eq!(
        order_gates(&plan, &mut String::new(), String::new()).unwrap_err(),
        "derives.cycle"
    );
    drop(plan);

    let mut invalid = contract::compile(&input).unwrap();
    invalid
        .code
        .to_mut()
        .extend([exact_plan::Opcode::LoadResource as u8, 255, 255, 255, 255]);
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        omit_unread_viewport(&mut invalid);
    }))
    .is_err());
}
