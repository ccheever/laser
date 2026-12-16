type Start = fn(
    &ProtocolObject<dyn MTLDevice>,
    &MTLRenderPipelineDescriptor,
) -> std::sync::mpsc::Receiver<Result<Obj<dyn MTLRenderPipelineState>, String>>;

fn sample(start: Start, count: u32) -> u128 {
    let device = ProtocolObject(Arc::new(103), PhantomData);
    let success = MTLRenderPipelineDescriptor(&[0]);
    let failure = MTLRenderPipelineDescriptor(&[1]);
    let start = std::hint::black_box(start);
    let clock = std::time::Instant::now();
    for i in 0..count {
        let ok = i % 2 == 0;
        let rx = start(&device, if ok { &success } else { &failure });
        match rx.try_recv().unwrap() {
            Ok(state) => assert!(ok && Arc::ptr_eq(&state.0, &device.0)),
            Err(text) => assert!(!ok && text == "failed"),
        }
        assert!(matches!(
            rx.try_recv(),
            Err(std::sync::mpsc::TryRecvError::Disconnected)
        ));
        assert_eq!(Arc::strong_count(&device.0), 1);
    }
    clock.elapsed().as_nanos()
}

fn main() {
    let start: Start = match std::env::args().nth(1).as_deref() {
        Some("rust") => reference::start_pipeline,
        Some("k") => adapter::start_pipeline,
        _ => panic!("expected rust or k"),
    };
    sample(start, 10_000);
    println!("{}", sample(start, 250_000));
}
