// Execute the real worker implementation. Only stable batch observations
// enter the deterministic trace. The unmodified tests force thread races.
#[test]
fn gv_worker_traces() {
    use std::{
        io::Write,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
            mpsc,
        },
        time::{Duration, Instant},
    };
    let mut out = std::io::BufWriter::new(
        std::fs::File::create(std::env::var_os("GV_TRACES").unwrap()).unwrap(),
    );
    for deny in 0..=8u32 {
        let mut kept: kept::Kept = Default::default();
        let mut events = vec![
            (1, 3, deny),
            (1, 2, 0),
            (1, 64, deny),
            (2, 0, 0),
            (2, 1, 0),
            (2, 8, 0),
            (1, 7, 0),
            (2, 9, 0),
            (4, 0, 0),
            (1, 8, deny),
            (3, 0, 0),
            (1, 7, 0),
            (2, 1, 0),
            (1, 7, 0),
            (2, 3, 0),
            (1, 7, 0),
            (2, 10, 0),
            (4, 0, 0),
        ];
        let mut x = 0x123abcedu32.wrapping_add(deny);
        for _ in 0..24 {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            events.push((1 + (x >> 28) % 4, (x >> 12) % 11, x % 9));
        }
        events.push((4, 0, 0));
        writeln!(out, "batch").unwrap();
        for (op, n, refuse) in events {
            let mut asked = 0;
            let ran = Arc::new(AtomicUsize::new(0));
            match op {
                1 => kept.grow(
                    n as usize,
                    || None,
                    || {
                        asked += 1;
                        if asked == refuse {
                            Err(std::io::ErrorKind::WouldBlock.into())
                        } else {
                            Ok(())
                        }
                    },
                ),
                2 => kept.run(
                    (0..n)
                        .map(|_| {
                            let ran = ran.clone();
                            Box::new(move || {
                                ran.fetch_add(1, Ordering::AcqRel);
                            }) as kept::Task
                        })
                        .collect(),
                ),
                3 => kept.whole(),
                4 => kept.end(),
                _ => unreachable!(),
            }
            let tally = kept.tally();
            let [made, returned, joined] = tally.read();
            writeln!(
                out,
                "pool {op} {n} {refuse} {asked} {} {} {} {} {made} {returned} {joined}",
                ran.load(Ordering::Acquire),
                kept.count(),
                tally.given.load(Ordering::Acquire),
                tally.woken.load(Ordering::Acquire)
            )
            .unwrap();
        }
    }
    // Keep the task blocked until the timed join really has timed out.
    for direct in [false, true] {
        for refuse in [false, true] {
            for panics in [false, true] {
                for resume_timed in [false, true] {
                    let (send, receive) = mpsc::channel();
                    let mut thread = thread_join::ThreadJoin::new(std::thread::spawn(move || {
                        receive.recv().unwrap();
                        if panics {
                            panic!("scripted worker panic");
                        }
                    }));
                    if refuse {
                        thread.refuse_spawn();
                    }
                    let mut refused = false;
                    let mut pending = false;
                    if !direct {
                        let mut first = thread.collect(Some(Instant::now()), None);
                        if let Err(ref error) = first {
                            assert_eq!(error.to_string(), "join helper spawn refused");
                            refused = true;
                            first = thread.collect(Some(Instant::now()), None);
                        }
                        pending = first.unwrap().is_none();
                        assert!(pending);
                    }
                    send.send(()).unwrap();
                    let deadline =
                        (!direct && resume_timed).then(|| Instant::now() + Duration::from_secs(5));
                    let done = thread.collect(deadline, None).unwrap().unwrap();
                    writeln!(
                        out,
                        "join {} {} {} {} {} {} {}",
                        direct as u8,
                        refuse as u8,
                        panics as u8,
                        resume_timed as u8,
                        refused as u8,
                        pending as u8,
                        done.is_err() as u8
                    )
                    .unwrap();
                }
            }
        }
    }
}

#[test]
fn gv_one_worker() {
    let mut pool: kept::Kept = Default::default();
    pool.grow(1, || None, || Ok(()));
    assert_eq!(pool.count(), 1);
    pool.end();
    assert_eq!(pool.count(), 0);
}

#[test]
fn gv_one_join() {
    let mut thread = thread_join::ThreadJoin::new(std::thread::spawn(|| {}));
    thread.collect(None, None).unwrap().unwrap().unwrap();
}
