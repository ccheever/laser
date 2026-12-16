// Injected inside pacing, with both the stock deque and the joined adapter.
pub fn measure(joined: bool) {
    use std::hint::black_box;
    use std::time::Instant;

    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..128 {
        let mut ring = joined.then(|| History::with_capacity(INSTRUMENT_FRAMES));
        let mut queue = (!joined).then(|| super::VecDeque::with_capacity(INSTRUMENT_FRAMES));
        for i in 0..1205u64 {
            let shown = match i % 3 {
                0 => Err("Ω\0x".to_owned()),
                1 => Err(String::new()),
                _ => Ok((usize::MAX - i as usize, f64::from_bits((1u64 << 63) + i))),
            };
            let item = black_box(Presented {
                submission: SubmissionId(u64::MAX - i),
                shown,
            });
            if let Some(log) = &mut ring {
                log.push(item);
            } else {
                super::record(queue.as_mut().unwrap(), item.submission, item.shown);
            }
            if !matches!(i, 0 | 1 | 598 | 599 | 600 | 1198 | 1199 | 1204) {
                continue;
            }
            let rows = match &ring {
                Some(log) => log.snapshot(),
                None => queue.as_ref().unwrap().iter().cloned().collect(),
            };
            for row in black_box(&rows) {
                let payload = match &row.shown {
                    Ok((id, when)) => (*id as u64) ^ when.to_bits(),
                    Err(text) => text.len() as u64,
                };
                checksum = checksum
                    .rotate_left(3)
                    .wrapping_add(row.submission.0 ^ payload);
            }
        }
    }
    println!("{} {checksum}", start.elapsed().as_nanos());
}
