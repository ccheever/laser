fn main() {
    let count = 65536;
    let (release, gate) = channel();
    let (wake, stopped) = channel();
    let w = Worker::start(
        count,
        move || {
            gate.recv().unwrap();
            probe()
        },
        move || wake.send(()).unwrap(),
    )
    .unwrap();
    let mut total = 0;
    let start = std::time::Instant::now();
    for node in 0..u32::try_from(count).unwrap() {
        total += w.post(Event::Press { node }).unwrap();
    }
    assert_eq!(w.post(Event::Back), Err(Verdict::QueueFull));
    let ns = start.elapsed().as_nanos();
    let count = u64::try_from(count).unwrap();
    assert_eq!(total, (count * (count + 1)) / 2);
    println!("{ns} {total}");
    let mailbox = w.mailbox();
    drop(w);
    release.send(()).unwrap();
    stopped.recv().unwrap();
    let published = mailbox.drain();
    let [Notification::Stopped { unrun, panicked: false }] = &published.notifications[..] else {
        panic!("missing terminal report")
    };
    assert!(unrun.iter().copied().eq(1..=count));
}
