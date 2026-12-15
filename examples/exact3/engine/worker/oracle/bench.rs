fn main() {
    let count = 65536;
    let (release, gate) = channel();
    let w = Worker::start(count, move || {
        gate.recv().unwrap();
        probe()
    }, || {}).unwrap();
    let mut total = 0;
    let start = std::time::Instant::now();
    for node in 0..count as u32 {
        total += w.post(Event::Press { node }).unwrap();
    }
    assert_eq!(w.post(Event::Back), Err(Verdict::QueueFull));
    let ns = start.elapsed().as_nanos();
    assert_eq!(total, (count as u64 * (count as u64 + 1))/2);
    println!("{ns} {total}");
    drop(w);
    release.send(()).unwrap();
}
