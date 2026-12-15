pub fn frames() {
    use exact_collection_api::{Cut, Located, Span, Ticket};
    fn emit(loan: RecordLoan, ticket: bool, expected: &[u8]) {
        let mut meta = vec![];
        for v in &loan.meta {
            meta.extend(v.to_be_bytes());
        }
        vector(
            "frame",
            &[
                &[
                    ticket.into(),
                    loan.meta.len().try_into().unwrap(),
                    loan.bytes.len().try_into().unwrap(),
                ],
                &meta,
                &loan.bytes,
                expected,
            ],
        );
    }
    for name in ["", "q\0é", "a"] {
        let c = fixture::SCHEMA.collection(fixture::MESSAGES).unwrap();
        let position = c.position(&fixture::message(name, -42.0)).unwrap();
        let v = Located {
            position: position.clone(),
            identity: Identity {
                collection: c.id,
                key: position.key.clone(),
            },
        };
        let mut bytes = vec![];
        v.write(&mut bytes).unwrap();
        emit(RecordLoan::located(&v), false, &bytes);
        for lo in [Cut::Low, Cut::Before(position.clone())] {
            for hi in [Cut::High, Cut::After(position.clone())] {
                let t = Ticket {
                    grant: u64::MAX,
                    source: 17,
                    collection: c.id,
                    span: Span {
                        lo: lo.clone(),
                        hi,
                        prefix: position.order[..c.prefix_len].to_vec(),
                    },
                    captured_seq: 42,
                    nonce: 19,
                };
                let mut bytes = vec![];
                t.write(&mut bytes).unwrap();
                emit(RecordLoan::ticket(&t), true, &bytes[..bytes.len() - 8]);
            }
        }
    }
}
