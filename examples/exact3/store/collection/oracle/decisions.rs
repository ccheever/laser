mod more {
    use super::{encode_head, vector};
    use exact_collection_api::origin::{OperationId, OriginHead, OriginRefusal};
    use exact_collection_api::{Cut, Refusal};
    struct Active {
        generation: u64,
        presented: Option<(u64, ())>,
    }
    fn credit(
        active: Active,
        revision: u64,
        generation: u64,
        base: u64,
        repaired: Option<u64>,
        refresh: bool,
    ) -> Result<Option<u8>, ()> {
        /*credit*/
        let pending = refresh || superseded || repair;
        Ok(Some(
            1 + 2 * accepted as u8
                + 4 * repair as u8
                + 8 * superseded as u8
                + 16 * pending as u8
                + 32 * (pending && superseded && !refresh) as u8
                + 64 * (pending && !superseded) as u8,
        ))
    }
    struct Origin {
        collection: Collection,
    }
    struct Collection {
        id: u32,
    }
    impl Origin {
        fn checked<T>(&self, x: Result<T, OriginRefusal>) -> Result<T, OriginRefusal> {
            x
        }
    }
    struct Edit {
        op: OperationId,
        collection: u32,
        expected_head: OriginHead,
        writes: Vec<()>,
    }
    fn origin_edit(origin: Origin, head: OriginHead, edit: Edit) -> Result<u64, OriginRefusal> {
        use OriginRefusal::*;
        /*edit*/
        Ok(seq)
    }
    struct Position {
        order: Vec<u8>,
    }
    struct Point {
        key: u8,
    }
    struct Ticket {
        span: Span,
    }
    struct Span {
        lo: Vec<u8>,
        hi: Vec<u8>,
        prefix: Vec<u8>,
    }
    struct Row {
        stamp: u64,
    }
    fn offer(at: Vec<u8>, unique: bool, prefix: bool) -> Result<(), Refusal> {
        let span = Span {
            lo: vec![1],
            hi: vec![4],
            prefix: vec![1],
        };
        let ticket = Ticket {
            span: Span {
                lo: vec![],
                hi: vec![],
                prefix: vec![1],
            },
        };
        let position = Position {
            order: vec![prefix as u8],
        };
        let point = Point { key: 1 };
        let mut supplied = exact_collection_api::ordered::Set::new();
        if !unique {
            supplied.add(1);
        }
        /*offer*/
        Ok(())
    }
    pub fn cases() {
        for base in 0..=4 {
            for bits in 0..16 {
                let active = Active {
                    generation: 2,
                    presented: if bits & 1 != 0 { Some((2, ())) } else { None },
                };
                let code = credit(
                    active,
                    3,
                    if bits & 2 != 0 { 1 } else { 2 },
                    base,
                    (bits & 4 != 0).then_some(1),
                    bits & 8 != 0,
                )
                .unwrap()
                .unwrap_or(0);
                vector("credit", &[&[bits, base as u8, code]]);
            }
        }
        for reverse in [false, true] {
            for from in &[
                Cut::Low,
                Cut::High,
                Cut::Before(exact_collection_api::Position {
                    order: vec![],
                    key: vec![],
                }),
            ] {
                for limit in [0, 1, 3, 5] {
                    let positions = vec![(); 3];
                    /*project*/
                    let family = vec![4, 8, 9];
                    let edge = match from {
                        Cut::Low => 0,
                        Cut::High => 2,
                        _ => 1,
                    };
                    let cut = vec![edge, 64];
                    /*bounds*/
                    vector(
                        "projection",
                        &[
                            &[
                                reverse as u8,
                                edge,
                                limit as u8,
                                complete as u8,
                                lo.len() as u8,
                            ],
                            &family,
                            &cut,
                            &lo,
                            &hi,
                        ],
                    );
                }
            }
            for a in 0..4 {
                let forward = !reverse;
                let at = &[a][..];
                /*near*/
                for b in 0..4 {
                    for c in 0..4 {
                        vector(
                            "near",
                            &[&[forward as u8, a, b, c, nearer(&[b], &[c]) as u8]],
                        );
                    }
                }
            }
        }
        for seq in [0, 1, u64::MAX] {
            let op = OperationId {
                epoch: 12,
                counter: 3,
            };
            let head = OriginHead {
                seq,
                last_op: (seq != 0).then_some(op),
            };
            for bits in 0..16u8 {
                for n in [0, 1, 8, 9] {
                    let expected_head = if bits & 1 != 0 {
                        OriginHead {
                            seq: 2,
                            last_op: Some(op),
                        }
                    } else {
                        head
                    };
                    let op = OperationId {
                        epoch: 12 + u64::from(bits & 4),
                        counter: 3 + u64::from(bits & 8),
                    };
                    let edit = Edit {
                        collection: 1 + u32::from(bits & 2),
                        op,
                        expected_head,
                        writes: vec![(); n],
                    };
                    let (code, next) = match origin_edit(
                        Origin {
                            collection: Collection { id: 1 },
                        },
                        head,
                        edit,
                    ) {
                        Ok(seq) => (4, seq),
                        Err(OriginRefusal::NotOpen) => (1, 0),
                        Err(OriginRefusal::Damaged) => (2, 0),
                        Err(OriginRefusal::EditSize(_)) => (3, 0),
                        _ => panic!(),
                    };
                    let a = encode_head(head);
                    vector(
                        "origin_edit",
                        &[
                            &[bits, n as u8, code, a.len() as u8],
                            &next.to_be_bytes(),
                            &a,
                            &encode_head(expected_head),
                        ],
                    );
                }
            }
        }
        for i in 0..6 {
            for mask in 0..4 {
                let ok = offer(vec![i], mask & 1 != 0, mask & 2 != 0).is_ok();
                let row = Row { stamp: i as u64 };
                let capture = 3;
                let order = &[1][..];
                let current = vec![mask];
                let omit = omit_marker!();
                vector("page_rules", &[&[i, mask, ok as u8, omit as u8]]);
            }
        }
    }
}
pub fn more() {
    more::cases()
}
