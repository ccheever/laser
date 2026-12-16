#[test]
fn gm_observe_compute_counter_attachment() {
    let device = MTLCreateSystemDefaultDevice().expect("Metal device");
    let set = timestamp_counter_set(&device).expect("counter set");
    let buffer = counter_sample_buffer(&device, &set, 64).expect("sample allocation");
    let desc = MTLComputePassDescriptor::computePassDescriptor();
    attach_compute_timestamps(&desc, &buffer, 62, 63);
    // SAFETY: the SDK always exposes slot zero for a compute pass.
    unsafe {
        let slot = desc.sampleBufferAttachments().objectAtIndexedSubscript(0);
        assert!(slot.sampleBuffer().is_some(), "missing compute sample buffer");
        assert_eq!(slot.startOfEncoderSampleIndex(), 62);
        assert_eq!(slot.endOfEncoderSampleIndex(), 63);
    }
}
