// The generator inserts the pinned Presented type, capacity and deque
// mutation before this function. Each row describes an ordered snapshot.
fn main() {
    let mut queue = VecDeque::with_capacity(pacing::INSTRUMENT_FRAMES);
    let mut prior = 0;
    for end in [0, 1, 2, 599, 600, 601, 1199, 1200, 1205] {
        for i in prior..end {
            let shown = match i % 3 {
                0 => Err("Ω\0x".to_owned()),
                1 => Err(String::new()),
                _ => Ok(((1usize << 63) + i, f64::from_bits((1u64 << 63) + i as u64))),
            };
            record(&mut queue, SubmissionId(u64::MAX - i as u64), shown);
        }
        let rows: Vec<_> = queue.iter().cloned().collect();
        let first = rows.first().map_or(0, |x| u64::MAX - x.submission.0);
        let mut errors = 0;
        for (j, row) in rows.iter().enumerate() {
            let i = first + j as u64;
            assert_eq!(row.submission.0, u64::MAX - i);
            match &row.shown {
                Ok((drawable, time)) => {
                    assert_eq!(*drawable as u64, (1u64 << 63) + i);
                    assert_eq!(time.to_bits(), (1u64 << 63) + i);
                }
                Err(s) => errors += s.len(),
            }
        }
        println!("{prior} {end} {} {first} {errors}", rows.len());
        prior = end;
    }
}
