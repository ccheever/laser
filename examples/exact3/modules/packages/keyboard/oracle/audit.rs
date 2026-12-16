use super::*;
#[test]
fn unclaimed_reply() {
    let mut h = native::KeyboardNativeHost::new_real(HostClockMode::GraphicalFrame);
    assert!(h.take_reply(1).is_none());
}

#[test]
fn queue_word_limits() {
    let max = u64::from(u32::MAX);
    assert_eq!(native::slot_capacity(max - 2), Some(u32::MAX as usize));
    assert_eq!(native::slot_capacity(max - 1), None);
    assert_eq!(native::slot_capacity(max + 1), None);
    assert_eq!(native::slot_capacity(u64::MAX), None);
}

#[test]
fn resumed_reply() {
    queued_dismiss();
}
