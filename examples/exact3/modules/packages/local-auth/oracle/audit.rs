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
