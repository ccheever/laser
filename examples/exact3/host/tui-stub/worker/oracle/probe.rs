fn bridge() -> Bridge {
    Bridge {
        coalescer: Mutex::default(),
        pending_replies: AtomicUsize::new(0),
        wake: Wake(Cell::new(false)),
        valid_resource_sources: Mutex::default(),
        mutation_sources: HashSet::new(),
        cmd_tx: Sender,
        event_wake_tx: Sender,
    }
}
fn main() {
    for count in 0..3u64 {
        println!("pub fn test_tui_worker_cell_{count}() -> bool:");
        for op in 0..3u32 {
            for i in 0..if op == 1 { 16 } else { 4 } {
                let d = i & 1u64;
                let t = (i >> 1) & 1;
                let all = i & 4 != 0;
                let valid = i & 8 != 0;
                let mut b = bridge();
                let s = b.coalescer.get_mut().unwrap();
                if count > 0 {
                    s.in_flight_by_source.insert("x".into(), count as usize);
                    s.ticket_to_source.insert(1, "x".into());
                }
                if d != 0 {
                    s.dirty_sources.insert("x".into());
                }
                if t != 0 {
                    s.trailing_sources.insert("x".into());
                }
                s.dirty_all = all;
                if valid {
                    b.valid_resource_sources
                        .get_mut()
                        .unwrap()
                        .insert("x".into());
                }
                let effect = match op {
                    0 => {
                        b.on_cancelled(&[1, 1]);
                        u32::from(b.wake.0.get())
                    }
                    1 => {
                        if b.take_refresh_sources().is_some() {
                            2
                        } else {
                            0
                        }
                    }
                    _ => {
                        b.dispatch_async(Call {
                            source: "x".into(),
                            capability: Capability(2),
                        });
                        0
                    }
                };
                let s = b.coalescer.get_mut().unwrap();
                let n = *s.in_flight_by_source.get("x").unwrap_or(&0) as u64;
                let dirty = u64::from(s.dirty_sources.contains("x"));
                let trailing = u64::from(s.trailing_sources.contains("x"));
                #[cfg(linked)]
                {
                    let mut cell = [count, d, t];
                    assert_eq!(
                        ffi::tui_worker_step(&mut cell, op, all, valid).unwrap(),
                        effect
                    );
                    assert_eq!(cell, [n, dirty, trailing]);
                }
                println!(
                    "\tif not tui_worker_compare(count: {count},d: {d},t: {t},op: {op},all: {all},valid: {valid},n: {n},dirty: {dirty},trailing: {trailing},effect: {effect}): return false"
                );
            }
        }
        println!("\treturn true\n");
    }
    println!("pub fn test_tui_worker_query() -> bool:");
    for i in 0..64 {
        let (tickets, dirty, dirty_all, trailing, trailing_all, pending) = (
            i & 1 != 0,
            i & 2 != 0,
            i & 4 != 0,
            i & 8 != 0,
            i & 16 != 0,
            i & 32 != 0,
        );
        let mut b = bridge();
        let s = b.coalescer.get_mut().unwrap();
        if tickets {
            s.ticket_to_source.insert(1, "x".into());
        }
        if dirty {
            s.dirty_sources.insert("x".into());
        }
        if trailing {
            s.trailing_sources.insert("x".into());
        }
        s.dirty_all = dirty_all;
        s.trailing_all = trailing_all;
        b.pending_replies.store(pending as usize, Ordering::Release);
        let n = u32::from(b.has_in_flight_or_dirty()) + 2 * u32::from(b.has_engine_work());
        #[cfg(linked)]
        assert_eq!(
            ffi::tui_worker_query(tickets, dirty, dirty_all, trailing, trailing_all, pending)
                .unwrap(),
            n
        );
        println!(
            "\tif tui_worker_query(tickets: {tickets},dirty: {dirty},dirty_all: {dirty_all},trailing: {trailing},trailing_all: {trailing_all},pending: {pending})!={n}: return false"
        );
    }
    println!("\treturn true\n\npub fn test_tui_worker_wait() -> bool:");
    for i in 0..8 {
        let (busy, quit, elapsed) = (i & 1 != 0, i & 2 != 0, i & 4 != 0);
        let n = match poll(Host { busy, quit }, if elapsed { 1 } else { 2 }) {
            Ok(()) => 0,
            Err(s) if s == "retry" => 1,
            Err(s) if s == "timed out waiting for async TS calls to settle" => 2,
            _ => panic!(),
        };
        #[cfg(linked)]
        assert_eq!(ffi::tui_worker_settle(busy, quit, elapsed).unwrap(), n);
        println!(
            "\tif tui_worker_settle(busy: {busy},quit: {quit},elapsed: {elapsed})!={n}: return false"
        );
    }
    println!("\treturn true");
}
