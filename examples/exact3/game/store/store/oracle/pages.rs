// Included inside the original fallback fixture, so the registration, data
// layout and component implementations are identical to the integration test.
fn numbers(rows: usize) -> Store {
    Store::new(rows, vec![(LIST, vec![Kind::saved::<Src>(Src::ID, "Src", rows)])])
}

fn page_observations() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for rows in [64, 512] {
        for width in [64, 512, usize::MAX] {
            let result = catch_unwind(|| Store::new(width,
                vec![(LIST, vec![Kind::saved::<Src>(Src::ID, "Src", rows)])]));
            println!("geometry,{rows},{},{},{}", width as u32, width >> 32, result.is_ok() as u32);
        }
        for locked in [false, true] {
            let mut s = numbers(rows);
            let e = s.spawn(Src(1));
            let lock = locked.then(|| s.read_only());
            for write in [false, true] {
                let ok = catch_unwind(AssertUnwindSafe(|| if write {
                    s.get_mut::<Src>(e).is_some()
                } else {
                    s.get::<Src>(e).is_some()
                })).unwrap_or(false);
                println!("freeze,{},{},{}", locked as u32, write as u32, ok as u32);
            }
            drop(lock);
            assert!(s.get_mut::<Src>(e).is_some());
        }
        for force in [false, true] {
            let mut s = numbers(rows);
            let all: Vec<_> = (0..rows*2).map(|_| s.spawn(Src(0))).collect();
            let held = s.capture();
            if force { s.work().inject(Fault::PrepareEveryWrite); }
            let mut seed = 0x7153_89cdu32;
            for step in 0..80 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let idx = match step {
                    0 | 1 => 0,
                    2 => 63,
                    3 => rows-1,
                    4 => rows,
                    5 => rows*2-1,
                    _ => seed as usize >> 16 & (2*rows-1),
                };
                let close = step % 13 == 0;
                if close { s.close_marks(); }
                s.work().reset();
                let start = s.revision();
                s.require_mut::<Src>(all[idx]).0 += 1;
                let c = s.work().counters();
                println!("edits,{rows},{},{step},{idx},{},{},{},{},{},{}", force as u32,
                    close as u32, start.0, s.revision().0, c.pages_prepared(), c.pages_copied(), c.rows_marked());
            }
            drop(held);
        }
        for mode in 0..3 {
            for pattern in 0..5 {
                let mut s = numbers(rows);
                for i in 0..rows {
                    let e = s.spawn(());
                    let selected = match pattern {
                        0 => true,
                        1 => i == 0,
                        2 => i == rows-1,
                        3 => i % 3 == 1,
                        _ => matches!(i, 0|2|63|64|126|508),
                    };
                    if selected { s.insert(e, Src(i as u32)); }
                }
                if mode == 1 { s.work().inject(Fault::DenseMarkEachRow); }
                if mode == 2 { s.work().inject(Fault::DenseSkipLastRow); }
                let since = s.revision();
                s.close_marks();
                s.work().reset();
                s.query::<&mut Src>().for_each_run(|_, r| r.iter_mut().for_each(|v| v.0 += 1));
                let c = s.work().counters();
                let column = &s.columns()[0];
                let (_, marks, _) = column.marked_words(since.0).next().unwrap();
                print!("published,{rows},{mode},{},{},{},{},{}", since.0, s.revision().0,
                    c.floors_set(), c.mark_passes(), c.rows_marked());
                for (i, &mark) in marks.iter().enumerate() {
                    let bits = column.page_word(0, i);
                    print!(",{},{},{},{}", bits as u32, bits>>32, mark as u32, mark>>32);
                }
                println!();
            }
        }
    }
    std::panic::set_hook(hook);
}
