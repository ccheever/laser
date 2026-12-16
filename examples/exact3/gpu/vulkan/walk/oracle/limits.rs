
#[test]
fn walk_limit_recovery() {
    let mut d = VulkanDevice::new();
    d.table.reset(u32::MAX);
    assert_eq!(d.recover_device().unwrap_err(), "device is live; fix: submit the next frame");
    assert!(d.loss.is_none());
    assert_eq!(d.generation(), u32::MAX);
    d.loss = Some("lost".into());
    assert_eq!(d.recover_device().unwrap_err(), "Vulkan generation exhausted; fix: open a new device");
    assert_eq!(d.generation(), u32::MAX);
    assert_eq!(d.loss.as_deref(), Some("lost"));
    d.table.reset(u32::MAX - 1);
    d.recover_device().unwrap();
    assert_eq!(d.generation(), u32::MAX);
    assert!(d.loss.is_none());
}

#[test]
fn walk_limit_faults() {
    for through in [0, 255, 256, 257, 511, 512, 513, u64::MAX] {
        let mut d = VulkanDevice::new();
        for i in 1..=513 {
            d.faults.push_back((i, SubmissionId(i), ReplyBody::PresentSkipped { surface: SurfaceId(7) }));
        }
        d.publish_faults(through);
        let last = through.min(513);
        assert!(d.replies.iter().map(|r| r.submission.0).eq(1..=last));
        assert!(d.faults.iter().map(|f| f.0).eq(last + 1..=513));
        d.publish_faults(u64::MAX);
        assert!(d.faults.is_empty());
        assert!(d.replies.iter().map(|r| r.submission.0).eq(1..=513));
    }
}
