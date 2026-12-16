use super::*;
use crate::native::*;
#[test]
fn unbound() {
    let mut edge = UnboundLocalAuthEdge::default();
    assert!(!edge.is_invalidated());
    assert!(!edge.capabilities().can_protect_secrets);
    edge.invalidate();
    assert!(edge.is_invalidated());
}

#[test]
fn abi_extent_limits() {
    let max = u32::MAX as usize;
    assert_eq!(abi_size(&[max - 1, 1], 1, 0), Some(max));
    assert_eq!(abi_size(&[max, 1], 1, 0), None);
    assert_eq!(abi_size(&[usize::MAX], 6, 64), None);
    let end = (max - 64) / 6;
    assert_eq!(abi_size(&[end], 6, 64), Some(end * 6 + 64));
    assert_eq!(abi_size(&[end + 1], 6, 64), None);
}

#[test]
fn public_capability_result() {
    use BiometricStrength::{StrongClass3, WeakClass2};
    use EvaluationEnvironment::{Device, Simulator};
    for (strength, passcode, env, result) in [
        (StrongClass3, false, Simulator, true),
        (WeakClass2, true, Simulator, false),
        (WeakClass2, true, Device, true),
        (WeakClass2, false, Device, false),
    ] {
        assert_eq!(
            LocalAuthCapabilities::evaluate(strength, passcode, env).can_protect_secrets,
            result
        );
    }
}

#[test]
fn streamed_reply() {
    let input = "x".repeat(65535) + "🦋" + &"\0\n\"".repeat(30000);
    let reply = caps_json(&input, true);
    assert_eq!(reply["biometry"], input);
    assert_eq!(reply["canProtectSecrets"], true);
}

#[test]
fn reducer_capability_field() {
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: exact_module_door::Binding::Double,
    };
    let input = ReducerInput::Call {
        request_id: 1,
        operation: "canAuthenticate".into(),
        args: Default::default(),
    };
    for (bio, expected) in [("strong-class3", true), ("weak-class2", false)] {
        let mut state = LocalAuthReducer.initial_state();
        state.durable["biometry"] = bio.into();
        let (_, effects) = LocalAuthReducer.step(&state, &input, &env);
        let [ReducerEffect::Reply {
            result: Ok(value), ..
        }] = effects.as_slice()
        else {
            panic!("missing capability reply")
        };
        assert_eq!(value["canProtectSecrets"], expected);
    }
}

#[test]
fn unbound_failure_text() {
    use exact_module_door::{
        lease::HostCoordinatorRegistry, Binding, DoorError, ModuleDoor, PermissionState,
        SessionGrants,
    };
    let mut grants = SessionGrants::default();
    grants.capabilities.insert("local-auth".into());
    let mut door = ModuleDoor::new(2, 1, Target::Ios, vec![schema()], grants, false).unwrap();
    door.bind_package(
        PACKAGE_ID,
        "default",
        Binding::Real,
        ["core".into()].into(),
        true,
        PermissionState::Granted,
    )
    .unwrap();
    let mut host = LocalAuthNativeHost::new(UnboundLocalAuthEdge::default());
    let mut registry = HostCoordinatorRegistry::default();
    let Err(DoorError::Custom { code, message }) =
        host.authenticate(&mut door, &mut registry, 1, true, true, "Unlock")
    else {
        panic!("missing failure reply")
    };
    assert_eq!(code, "Unavailable");
    assert_eq!(message, "local-auth failed: Unavailable");
}
