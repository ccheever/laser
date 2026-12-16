pub fn observe(events: &'static [u32], connected: bool) -> Vec<(Result<u32, String>, bool)> {
    let device = ProtocolObject(Arc::new(103), PhantomData);
    let desc = MTLRenderPipelineDescriptor(events);
    let mut answers = Vec::new();
    if connected {
        for result in start_pipeline(&device, &desc) {
            if let Ok(ref state) = result {
                assert!(Arc::ptr_eq(&state.0, &device.0));
            }
            answers.push((result.map(|s| *s.0), true));
        }
    } else {
        let (send, receive) = mpsc::channel();
        drop(receive);
        let (observe, reports) = mpsc::channel();
        compile_pipeline(&device, &desc, move |result| {
            let value = result.as_ref().map(|s| *s.0).map_err(Clone::clone);
            let sent = send_pipeline_result(&send, result);
            observe.send((value, sent)).unwrap();
        });
        answers.extend(reports);
    }
    assert_eq!(Arc::strong_count(&device.0), 1, "unclaimed retain");
    answers
}
