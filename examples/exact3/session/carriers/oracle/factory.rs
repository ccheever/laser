// The host stand-in returns the application path as its executable.
// Exercise the unchanged Rust builder and channel against the same
// callbacks as the adapter, including failures before publication.
fn factory_trace() {
    let app = Path::new("exe");
    let factory = built()(app).unwrap();
    println!("built {:?}", factory().get_program());
    let refused = registered(Arc::new(|_| Err("missing".into())))(app);
    let mut denied = Carried::<CapabilityInfo>::new(refused, CarrierStarts::default());
    for key in 0..2 {
        let replies = denied.ask(key, cap(key), "source".into(), vec![]);
        let Reply::Called(Err(f)) = &replies[0].1 else {
            panic!()
        };
        println!("denied {key} {}", f.message);
    }
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = calls.clone();
    let callback = registered(Arc::new(move |_| {
        let count = count.clone();
        Ok(Box::new(move || {
            let n = count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Command::new(if n == 0 { "fail" } else { "ok" })
        }))
    }));
    let mut channel = CarrierChannel::new(callback(app).unwrap());
    for key in [9, 9, 9, 10] {
        let got = channel.carried.ask(key, cap(key), "s".into(), vec![]);
        let outcome = match got.as_slice() {
            [(_, Reply::Called(Err(f)))] => &f.message[..],
            [] => "pending",
            _ => panic!(),
        };
        println!(
            "ask {key} {outcome} {}",
            calls.load(std::sync::atomic::Ordering::Relaxed)
        );
        if key == 10 {
            channel.retire();
        }
    }
    channel.carried.ask(9, cap(9), "s".into(), vec![]);
    println!(
        "restart {}",
        calls.load(std::sync::atomic::Ordering::Relaxed)
    );
}
