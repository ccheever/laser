pub fn cases() {
    use exact_collection_api::{Cut, Span};
    for script in [
        vec![
            (1, 1, 1),
            (1, 7, 1),
            (2, 1, 7),
            (2, 2, 9),
            (3, 0, 0),
            (2, 2, 6),
            (2, 2, 8),
            (3, 0, 0),
            (4, 1, 1),
            (4, 2, 1),
        ],
        vec![
            (1, 1, 1),
            (1, 1, 2),
            (5, 0, 1),
            (5, 0, 0),
            (5, 2, 1),
            (5, 2, 0),
            (6, 1, 2),
            (6, 1, 1),
            (7, 2, 4),
            (6, 1, 1),
            (7, 1, 4),
            (6, 1, 1),
            (3, 0, 0),
            (6, 2, 2),
            (1, 4, 2),
            (8, 2, 0),
            (6, 3, 2),
            (1, 4, 2),
            (7, 0, 0),
            (3, 0, 0),
            (6, 4, 2),
        ],
        vec![
            (1, 1, 1),
            (1, 4, 2),
            (2, 1, 1),
            (2, 2, 7),
            (2, 1, 9),
            (2, 1, 6),
            (9, 1, 8),
            (9, 1, 9),
            (3, 0, 0),
            (9, 2, 6),
            (9, 2, 7),
            (4, 2, 1),
            (4, 2, 2),
            (4, 2, 2),
            (10, 0, 0),
            (1, 1, 1),
        ],
        (0..65)
            .map(|_| (1, 1, 1))
            .chain([(4, 1, 1), (1, 2, 2)])
            .collect(),
        vec![
            (1, 1, 1),
            (1, 6, 2),
            (2, 2, 3),
            (2, 1, 8),
            (3, 0, 0),
            (4, 1, 1),
            (9, 1, 6),
            (9, 2, 1),
            (2, 2, 9),
            (3, 0, 0),
            (8, 2, 0),
        ],
    ] {
        let mut state = Tickets::default();
        let mut edits = TicketEdits::default();
        let mut seen = vec![];
        let mut trace = vec![];
        let cuts = |lo, hi| SpanKeys {
            prefix: vec![],
            lo: vec![lo],
            hi: vec![hi],
        };
        for (op, a, b) in script {
            let arg = || &seen[a as usize - 1];
            let result = match op {
                1 => {
                    let ticket = Ticket {
                        grant: b as u64,
                        source: 1,
                        collection: 1,
                        span: Span {
                            prefix: vec![],
                            lo: Cut::Low,
                            hi: Cut::High,
                        },
                        captured_seq: a as u64,
                        nonce: 0,
                    };
                    match state.capture(ticket, cuts(0, 2)) {
                        Ok(t) => {
                            let n = t.nonce as u8;
                            seen.push(t);
                            n
                        }
                        Err(Refusal::TooManyTickets) => 255,
                        _ => panic!(),
                    }
                }
                2 => {
                    edits.record(&state, 1, vec![a], b as u64);
                    0
                }
                3 => {
                    std::mem::take(&mut edits).publish(&mut state);
                    0
                }
                4 => state.cancel(b as u64, arg()).is_ok() as u8,
                5 => state.covers(1, &[], &[a], b != 0) as u8,
                6 => edits.validate(&state, b as u64, arg()).is_ok() as u8,
                7 => {
                    edits.retire(1, (b != 0).then(|| cuts(a, b)).as_ref());
                    0
                }
                8 => {
                    state.end(a as u64);
                    0
                }
                9 => edits.protected(&state, 1, &[a], b as u64) as u8,
                10 => {
                    state.clear();
                    0
                }
                _ => unreachable!(),
            };
            let stamp = |key| {
                state
                    .books
                    .get(&1)
                    .and_then(|book| book.removed.get(&vec![key]))
                    .copied()
                    .unwrap_or(0) as u8
            };
            trace.extend([op, a, b, result, stamp(1), stamp(2)]);
        }
        super::vector("ticket", &[&trace]);
    }
}
