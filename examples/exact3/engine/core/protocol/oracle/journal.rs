pub fn collect() {
    log_vectors();
    paged_vectors();
    reset_vectors();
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

// The log's vectors. log.bin: seeded sequences of a turn's journal calls on
// a fresh session, each followed by what the journal holds after it.
// paged.bin: the paged preimage list under pushes, pops and truncations.
// resets.bin: reset_step over seeded scratch extents and budgets.
fn probe_next(seed: &mut u64, n: u32) -> u32 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*seed >> 33) as u32) % n
}
const PROBE_SLOTS: u32 = 6;
fn probe_stamp(bytes: &mut Vec<u8>, s: TouchStamp) {
    bytes.extend([s.turn.0 as u8, s.watermark as u8]);
}
// A record as K's words name it: tag, key and the mark it displaced.
fn probe_record(u: &Undo) -> (u8, u8, TouchStamp) {
    let none = TouchStamp::default();
    match u {
        Undo::Keyed(_, p) => (1, 0, *p),
        Undo::Binding(k, _) => (2, *k as u8, none),
        Undo::Layout(slot, p) => (4, *slot as u8, *p),
        Undo::LayoutPage(slot) => (5, *slot as u8, none),
        Undo::Body(_) => (6, 0, none),
        Undo::Named(slot) => (7, *slot as u8, none),
        Undo::Insets(_) => (8, 0, none),
        Undo::FontViewport(_) => (10, 0, none),
        Undo::Heads(_, p) => (13, 0, *p),
        Undo::MetaPage(slot) => (14, *slot as u8, none),
        Undo::Meta(slot, _, p) => (15, *slot as u8, *p),
        Undo::NodePage(slot) => (16, *slot as u8, none),
        Undo::Node(slot, _, p) => (17, *slot as u8, *p),
        _ => (255, 0, none),
    }
}
fn probe_state(bytes: &mut Vec<u8>, j: &TxnJournal, result: u8) {
    bytes.extend([result, j.records.len() as u8]);
    match j.records.last() {
        Some(u) => {
            let (tag, key, previous) = probe_record(u);
            let stood = matches!(u, Undo::Layout(..)) && j.layout_rows.last().is_some_and(|r| r.1);
            bytes.extend([tag, key, stood as u8]);
            probe_stamp(bytes, previous);
        }
        None => bytes.extend([255, 0, 0, 0, 0]),
    }
    for s in [j.stamp, j.head_mark, j.keyed_mark] {
        probe_stamp(bytes, s);
    }
    for marks in [&j.meta_marks, &j.node_marks, &j.layout_marks] {
        for slot in 0..PROBE_SLOTS {
            probe_stamp(bytes, marks.get(slot).copied().unwrap_or_default());
        }
    }
}
fn log_vectors() {
    let mut seed = 0x6c6f_6720_6b31u64;
    let mut bytes = Vec::new();
    let cases = 100u32;
    bytes.extend(cases.to_le_bytes());
    for _ in 0..cases {
        let mut s = crate::CoreSession::new(1);
        let mut j = TxnJournal::default();
        let mut scopes = Vec::new();
        let ops = 20 + probe_next(&mut seed, 12);
        bytes.push(ops as u8);
        for _ in 0..ops {
            // Turns, scopes and replays come often enough to meet marks of
            // an earlier turn and of an outer scope.
            let op = probe_next(&mut seed, 16) as u8;
            let a = probe_next(&mut seed, PROBE_SLOTS) as u8;
            let b = probe_next(&mut seed, 6) as u8;
            let slot = u32::from(a);
            let mut page = 0u8;
            let mut result = 1u8;
            match op {
                0 => j.begin(DedupStamp(1 + u64::from(a % 3))),
                1 => {
                    let start = j.records.len();
                    scopes.push(core::mem::replace(&mut j.stamp.watermark, start));
                }
                2 => match scopes.pop() {
                    Some(previous) => j.stamp.watermark = previous,
                    None => result = 0,
                },
                3 => j.before_heads(s.arena.heads).unwrap(),
                4 => j.before_keyed(&s.keyed).unwrap(),
                5 => {
                    // As SlotAllocator::write does.
                    if s.arena.rows.get(slot).is_none() {
                        page = 1;
                        j.reserve_one().unwrap();
                        s.arena.rows.ensure(slot).unwrap();
                        j.record(Undo::MetaPage(slot));
                    }
                    let old = *s.arena.rows.get(slot).unwrap();
                    j.before_meta(slot, old).unwrap();
                }
                6 => {
                    page = s.nodes.rows.get(slot).is_none() as u8;
                    result = j.before_node(slot, &mut s.nodes).unwrap() as u8;
                }
                7 => {
                    page = s.layout.rows.rows.get(slot).is_none() as u8;
                    let id = SlotId { slot, generation: 0 };
                    j.before_layout(id, &mut s.layout.rows).unwrap();
                }
                8 => j.before_named(slot).unwrap(),
                9 => j.before_body(s.layout.body).unwrap(),
                // Insets restore only into linked safe-area state: a second named slot.
                10 => j.before_named(slot + 8).unwrap(),
                11 => j.before_font_viewport([f32::from(a), 1.5]).unwrap(),
                12 => j.binding_removed(u64::from(a) + 40, Vec::new()).unwrap(),
                _ => {
                    // A step from the turn's start, from past the end or from
                    // the scope's start, of b records (5: all).
                    let start = match a {
                        0 => 0,
                        1 => j.records.len() + 1,
                        _ => j.stamp.watermark,
                    };
                    let limit = if b == 5 { usize::MAX } else { usize::from(b) };
                    result = match j.replay_step(start, &mut s, limit) {
                        Ok((done, _)) => done as u8,
                        Err(_) => 2,
                    };
                }
            }
            bytes.extend([op, a, b, page]);
            probe_state(&mut bytes, &j, result);
        }
    }
    std::fs::write("log.bin", bytes).unwrap();
}
fn paged_vectors() {
    let mut seed = 0x7061_6765_64u64;
    let mut bytes = Vec::new();
    let mut rows = Paged::<u32, 4>::default();
    let ops = 3000u32;
    bytes.extend(ops.to_le_bytes());
    for _ in 0..ops {
        let op = probe_next(&mut seed, 8);
        let mut arg = 0u32;
        match op {
            0..=3 => {
                rows.reserve_one().unwrap();
                rows.push(op);
            }
            4 | 5 => {
                rows.pop();
            }
            6 => rows.reserve_one().unwrap(),
            _ => {
                arg = probe_next(&mut seed, rows.len() as u32 + 3);
                rows.truncate(arg as usize);
            }
        }
        let pages = rows.pages();
        bytes.push(op as u8);
        bytes.extend((arg as u16).to_le_bytes());
        bytes.extend((rows.len() as u16).to_le_bytes());
        bytes.extend([pages.len() as u8, pages.last().map_or(0, |p| p.len()) as u8, rows.pages.len() as u8]);
    }
    std::fs::write("paged.bin", bytes).unwrap();
}
fn reset_vectors() {
    use crate::{
        scene_delta::SpliceBatch,
        splices::{SceneBase, SpliceEdit},
    };
    let mut seed = 0x7265_7365_74u64;
    let mut bytes = Vec::new();
    let id = SlotId::initial(7);
    let edit = SpliceEdit::Require {
        index: 0,
        handle: id,
    };
    let batch = |n: u32| SpliceBatch {
        base: SceneBase {
            acknowledged: 1,
            frozen: None,
            head: 1,
        },
        parent: id,
        edits: alloc::vec![edit.clone(); n as usize],
    };
    let cases = 600u32;
    bytes.extend(cases.to_le_bytes());
    for _ in 0..cases {
        let mut s = TurnScratch::default();
        s.journal.begin(DedupStamp(3));
        let fill = |s: &mut TurnScratch, seed: &mut u64| {
            let mut n = [0u8; 5];
            for (i, k) in n.iter_mut().enumerate() {
                *k = probe_next(seed, 4) as u8;
                for _ in 0..*k {
                    match i {
                        0 => s.journal.before_named(1).unwrap(),
                        1 => s.journal.layout_rows.push((id, false)),
                        2 => s.writes.push(Write::Remove(id)),
                        3 => s.touched.push(id),
                        _ => s.effects.push(11),
                    }
                }
            }
            n
        };
        let before = fill(&mut s, &mut seed);
        for _ in 0..probe_next(&mut seed, 3) {
            s.splices.push(batch(probe_next(&mut seed, 4)));
        }
        s.document = Some(id);
        let w = s.mark();
        s.document = None;
        let after = fill(&mut s, &mut seed);
        if let Some(last) = s.splices.last_mut() {
            for _ in 0..probe_next(&mut seed, 3) {
                last.edits.push(edit.clone());
            }
        }
        for _ in 0..probe_next(&mut seed, 4) {
            s.splices.push(batch(probe_next(&mut seed, 4)));
        }
        let budget = probe_next(&mut seed, 24) as u8;
        bytes.push(budget);
        bytes.extend(before);
        bytes.extend([w.splices as u8, w.splice_edits as u8, w.records as u8]);
        bytes.extend(after);
        bytes.push(s.journal.stamp.watermark as u8);
        bytes.push(s.splices.len() as u8);
        bytes.extend(s.splices.iter().map(|b| b.edits.len() as u8));
        let done = s.reset_step(w, usize::from(budget));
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
            s.splices.last().map_or(0, |b| b.edits.len()) as u8,
        ]);
    }
    std::fs::write("resets.bin", bytes).unwrap();
}
