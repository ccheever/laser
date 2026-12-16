pub(crate) fn on_main(work: impl FnOnce(objc2::MainThreadMarker) + Send + 'static) {
    let main = objc2::MainThreadMarker::new();
    match gm_callbacks::gm_on_main(main.is_some()).unwrap() {
        1 => work(main.expect("main thread")),
        2 => dispatch2::DispatchQueue::main()
            .exec_async(move || work(objc2::MainThreadMarker::new().expect("main queue"))),
        _ => unreachable!(),
    }
}
