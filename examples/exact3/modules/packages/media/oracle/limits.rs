fn limits(wide: &str) -> Value {
    let mut capture = CaptureSession::new(8200);
    for seq in 0..8300 {
        capture
            .push_pcm_chunk(PcmChunk {
                seq,
                sample_rate_hz: 44100,
                channels: 2,
                duration_ms: 10,
                peak_permille: 100,
            })
            .unwrap();
    }
    let drained = capture.drain_pcm_tap(usize::MAX);
    assert_eq!(drained.len(), 8201);
    assert!(matches!(
        drained[0],
        exact_module_door::streams::LossTolerantRecord::Gap {
            dropped_count: 100,
            ..
        }
    ));
    for (index, record) in drained.iter().enumerate().skip(1) {
        assert!(
            matches!(record,exact_module_door::streams::LossTolerantRecord::Item {value, ..} if value.seq == 99+index as u64)
        );
    }
    let root = std::env::temp_dir();
    let prefix = "w".repeat(wide.len());
    let error = native::create_unique_capture_file(&root, 1, 2, &prefix, "bin", b"x").unwrap_err();
    assert!(matches!(error, MediaError::InvalidConfig(_)));
    json!({"drained":drained.len(),"prefix_bytes":prefix.len(),"refusal":format!("{error:?}")})
}
