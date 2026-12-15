use super::*;
#[test]
fn unclaimed_reply() {
    let mut h = native::KeyboardNativeHost::new_real(HostClockMode::GraphicalFrame);
    assert!(h.take_reply(1).is_none());
}
