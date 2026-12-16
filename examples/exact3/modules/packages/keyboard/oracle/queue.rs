// The stock declaration has no resources. Inject one into the door
// fixture so a second owner actually goes through the wake path.
fn queued_dismiss() {
    use exact_module_door::{
        lease::HostCoordinatorRegistry, streams::HostClockMode, Binding, CallOrigin, ModuleDoor,
        PermissionState, SessionGrants,
    };
    use exact_module_schema::{ResourceKey, Target};
    use native::{HostReply, KeyboardNativeHost};
    let mut declaration = schema();
    declaration.operations[0].resources = vec![ResourceKey::new(PACKAGE_ID, "dismiss-test")];
    let mut door = ModuleDoor::new(
        40,
        1,
        Target::Ios,
        vec![declaration],
        SessionGrants::default(),
        false,
    )
    .unwrap();
    door.bind_package(
        PACKAGE_ID,
        "default",
        Binding::Real,
        ["core".into()].into(),
        true,
        PermissionState::Granted,
    )
    .unwrap();
    let mut coords = HostCoordinatorRegistry::default();
    let (held, _) = door
        .admit_call(
            &mut coords,
            PACKAGE_ID,
            "dismiss",
            &Default::default(),
            1,
            CallOrigin::App,
            false,
            true,
            false,
            None,
            None,
        )
        .unwrap();
    let mut host = KeyboardNativeHost::new_real(HostClockMode::GraphicalFrame);
    let HostReply::Pending { request_id } = host.dismiss(&mut door, &mut coords, 2, true).unwrap()
    else {
        panic!("expected contention")
    };
    let (result, ready) =
        door.deliver_reply_waking(&mut coords, held.request_id, &Ok(serde_json::Value::Null));
    result.unwrap();
    assert_eq!(ready.len(), 1);
    let mut replies = host.resume(&mut door, &mut coords, ready);
    assert_eq!(replies.len(), 1);
    let (resumed, reply) = replies.pop().unwrap();
    assert_eq!(resumed, request_id);
    assert_eq!(reply.unwrap(), serde_json::Value::Null);
    assert_eq!(door.pending_call_count(), 0);
    host.destroy(&mut door, &mut coords);
}
