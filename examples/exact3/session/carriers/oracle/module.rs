// The module can reply before submission returns. The mailbox must
// already contain the saved capability and its lock must be free.
fn module_trace() {
    let app = Path::new("fixture");
    let failed = module_carrier(app, vec![], Box::new(|_, _, _| Err("denied".into())));
    println!("factory {}", failed.err().unwrap());
    let mut c = module_carrier(
        app,
        vec![7, 0, 255],
        Box::new(|name, bytes, hear| {
            println!("factory {} {bytes:?}", name.display());
            Ok(Box::new(move |ask| {
                println!("module {} {} {:?}", ask.key, ask.source, ask.args);
                for data in [ask.args, vec![99]] {
                    hear(Heard::Answered(Answer {
                        key: ask.key,
                        reply: Reply::Called(Ok(data)),
                    }));
                }
            }))
        }),
    ).unwrap();
    for ticket in [0, u64::MAX] {
        assert!(c.ask(ticket, (5, 8), "é".into(), vec![0, 7]).is_empty());
        let replies = c.receive(Duration::ZERO);
        let [((a, b), Reply::Called(Ok(data)))] = replies.as_slice() else { panic!() };
        println!("answer {a} {b} {data:?}");
        assert!(c.receive(Duration::ZERO).is_empty());
    }
    c.inbox.put(0, Heard::Ended("closed".into()));
    assert!(c.receive(Duration::ZERO).is_empty());
    let replies = c.ask(0, (5, 9), "s".into(), vec![]);
    let Reply::Called(Err(f)) = &replies[0].1 else { panic!() };
    println!("closed {}", f.message);
    let observer = CarrierStarts::counting();
    for program in ["fail", "ok", "ok"] {
        let mut channel = CarrierChannel::with_starts(
            Box::new(move || Command::new(program)), observer.clone());
        channel.carried.ask(1, cap(1), "s".into(), vec![]);
        channel.carried.ask(2, cap(2), "s".into(), vec![]);
        println!("starts {program} {}", observer.count());
    }
}
