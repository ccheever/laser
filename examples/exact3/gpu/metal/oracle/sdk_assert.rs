#[test]
fn gm_observe_render_counter_attachment() {
    let device = MTLCreateSystemDefaultDevice().expect("Metal device");
    let set = timestamp_counter_set(&device).expect("timestamp set");
    let buffer = counter_sample_buffer(&device, &set, 64).expect("sample allocation");
    assert_eq!(buffer.sampleCount(), 64);
    let pass = pass_descriptor().unwrap();
    attach_pass_timestamps(&pass, &buffer, 62, 63);
    // SAFETY: the SDK always exposes slot zero for a render pass.
    unsafe {
        let a = pass.sampleBufferAttachments().objectAtIndexedSubscript(0);
        assert!(
            a.sampleBuffer().is_some(),
            "missing timestamp sample buffer"
        );
        assert_eq!(a.startOfVertexSampleIndex(), 62);
        assert_eq!(a.endOfVertexSampleIndex(), MTLCounterDontSample);
        assert_eq!(a.startOfFragmentSampleIndex(), MTLCounterDontSample);
        assert_eq!(a.endOfFragmentSampleIndex(), 63);
    }
    assert_eq!(
        buffer_error("failure"),
        "Metal counter sample buffer: failure"
    );
}
