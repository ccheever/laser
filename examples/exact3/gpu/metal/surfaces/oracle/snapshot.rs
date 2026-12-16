use exact_gpu_metal::{CapturedFrame, SnapshotSink};
use std::sync::atomic::Ordering;

#[test]
fn publish_and_replace() {
    let sink = SnapshotSink::default();
    assert!(!sink.is_enabled());
    assert!(sink.read().is_none());
    sink.offscreen_probe.store(true, Ordering::Release);
    assert!(!sink.is_offscreen_probe());
    sink.enable(true);
    assert!(sink.is_enabled() && sink.is_offscreen_probe());
    sink.enable(false);
    assert!(!sink.is_offscreen_probe());
    for i in 1..=2 {
        sink.publish(12, 16, vec![i; 12 * 16 * 4]);
        let mut row = sink.read().unwrap();
        assert_eq!((row.width, row.height, row.generation), (12, 16, i as u64));
        row.bgra8[0] = 0;
        assert_eq!(sink.read().unwrap().bgra8, vec![i; 12 * 16 * 4]);
    }
    *sink.latest.lock().unwrap() = Some(CapturedFrame {
        width: 0,
        height: 0,
        generation: u64::MAX,
        bgra8: vec![],
    });
    sink.publish(1, 1, vec![1, 2, 3, 4]);
    let row = sink.read().unwrap();
    assert_eq!(row.generation, u64::MAX);
    assert_eq!(row.bgra8, [1, 2, 3, 4]);
}
