fn reserve_input(engine: &mut SessionLoader<CoreEngine>, held: usize, event: Event) -> Verdict {
    let held = held.try_into().unwrap();
    let posted = engine.engine.posted_len();
    let mut done = 0;
    let mut previous = Verdict::Queued;
    loop {
        match k::aim_reserve(cfg!(exact_native), held, done, previous as u32).unwrap() {
            0 => return engine.post(event),
            1 => {
                previous = engine.post(Event::Back);
                done += 1;
            }
            2 => {
                let v = engine.post(event);
                let mut queue = engine.engine.take_posted_events();
                let input = k::aim_run_posted(v as u32)
                    .unwrap()
                    .then(|| queue.pop().unwrap());
                queue.truncate(posted);
                queue.extend(input);
                engine.engine.restore_posted_events(queue);
                return v;
            }
            _ => unreachable!(),
        }
    }
}
