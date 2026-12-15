pub fn collect() {
    let mut bytes = Vec::new();
    for ceiling in [0, 2, 3, 7, u64::MAX] {
        for revision in [0, 1, 3, 4, 5, 7, u64::MAX - 3, u64::MAX - 2, u64::MAX] {
            for stamp in [0, 6, u64::MAX - 1, u64::MAX] {
                for (query_writes, outcome_records) in [(0, 1), (1, 1), (u32::MAX, 1), (0, 0)] {
                    let mut r = PreAdmissionReserve {
                        revision: Revision(revision),
                        stamp: DedupStamp(stamp),
                        ..Default::default()
                    };
                    let ok = r
                        .reserve(Limits {
                            clock_ceiling: ceiling,
                            query_writes,
                            outcome_records,
                            ..Default::default()
                        })
                        .is_ok();
                    let next = r.next_revision(Revision(revision)).is_ok();
                    for x in [
                        revision,
                        stamp,
                        ceiling,
                        u64::from(query_writes),
                        outcome_records as u64,
                        ok as u64,
                        r.reserved_end.0,
                        r.revision.0,
                        r.stamp.0,
                        next as u64,
                    ] {
                        bytes.extend(x.to_le_bytes());
                    }
                }
            }
        }
    }
    std::fs::write("clocks.bin", bytes).unwrap();
    let mut bytes = Vec::new();
    for n in 0..8 {
        for keep in 0..8 {
            let mut r = PreAdmissionReserve::default();
            for i in 0..6 {
                r.reserve(Limits {
                    query_writes: 2,
                    ..Default::default()
                })
                .unwrap();
                for _ in 0..i % 3 {
                    r.issue_query_revision().unwrap();
                }
                if i < 5 {
                    r.finish(None, None, || Ok(())).unwrap();
                }
            }
            bytes.push(r.forget(n, Some(keep)) as u8);
            for row in &r.records {
                bytes.push(row.revision.0 as u8);
            }
        }
    }
    std::fs::write("outcomes.bin", bytes).unwrap();
}
