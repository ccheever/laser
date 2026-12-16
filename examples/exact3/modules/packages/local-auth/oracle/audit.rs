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
