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
    use crate::{
        scene_delta::SpliceBatch,
        splices::{SceneBase, SpliceEdit},
    };
    let mut bytes = Vec::new();
    let id = SlotId::initial(7);
    let edit = SpliceEdit::Require {
        index: 0,
        handle: id,
    };
    let batch = |n| SpliceBatch {
        base: SceneBase {
            acknowledged: 1,
            frozen: None,
            head: 1,
        },
        parent: id,
        edits: alloc::vec![edit.clone();n],
    };
    for budget in 0..28 {
        let mut s = TurnScratch::default();
        s.splices.push(batch(1));
        s.journal.begin(DedupStamp(42));
        s.journal.before_named(7).unwrap();
        s.document = Some(id);
        let w = s.mark();
        s.document = None;
        s.splices[0].edits.push(edit.clone());
        for n in [3, 0, 5] {
            s.splices.push(batch(n));
        }
        for _ in 0..2 {
            s.journal.before_named(8).unwrap();
            s.journal.layout_rows.push((id, false));
            s.writes.push(Write::Remove(id));
            s.touched.push(id);
            s.effects.push(11);
        }
        let done = s.reset_step(w, budget);
        bytes.extend([
            done as u8,
            s.journal.stamp.watermark as u8,
            s.document.is_some() as u8,
            s.journal.records.len() as u8,
            s.journal.layout_rows.len() as u8,
            s.writes.len() as u8,
            s.touched.len() as u8,
            s.effects.len() as u8,
            s.splices.len() as u8,
            s.splices.last().unwrap().edits.len() as u8,
        ]);
    }
    std::fs::write("scratch.bin", bytes).unwrap();
}
