// Only the temporary instrumented bindings call this, after a successful
// return across the K ABI. Reset between methods so one cannot cover another.
thread_local! {
    static RETURNS: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}
fn returned(name: &'static str) {
    RETURNS.with(|v| v.borrow_mut().push(name));
}
fn require_calls<T>(method: &str, required: &[&str], f: impl FnOnce() -> T) -> T {
    RETURNS.with(|v| v.borrow_mut().clear());
    let result = f();
    let seen = RETURNS.with(|v| v.take());
    for name in required {
        assert!(
            seen.contains(name),
            "{method} bypassed {name}, observed {seen:?}"
        );
    }
    println!("[{method:?},{seen:?}]");
    result
}

struct ReadStore;
impl queue::Store for ReadStore {
    type Reply = u32;
    fn read(&mut self, data: &[u8]) -> u32 {
        data[0] as u32
    }
    fn debt(&self, _: usize) -> u32 {
        0
    }
    fn apply(&mut self, _: &[u8], _: bool) -> queue::Applied<u32> {
        unreachable!()
    }
    fn barrier(&mut self, _: &[u8]) -> Result<u32, u32> {
        unreachable!()
    }
    fn maintain(&mut self) -> Option<bool> {
        Some(false)
    }
    fn reclaim(&mut self) -> Option<bool> {
        None
    }
}

fn calls() {
    let (coverage, begin, batch) = requests();
    let mut s = require_calls("source.open", &["ch_lifetime"], || {
        source::Source::open(store()).unwrap()
    });
    let id = 1u32.to_be_bytes();
    require_calls("source.read", &["ch_read", "ch_record_schema"], || {
        s.read(0, &id)
    })
    .unwrap();
    let mut lookup = id.to_vec();
    vec![Value::Unsigned(1)].write(&mut lookup).unwrap();
    require_calls("source.lookup", &["ch_read", "ch_bare"], || {
        s.read(1, &lookup)
    })
    .unwrap();
    require_calls("source.coverage", &["ch_source", "ch_bare"], || {
        s.coverage(&coverage)
    })
    .unwrap();
    let ticket = require_calls(
        "source.begin_page",
        &["ch_source", "ch_record_schema"],
        || s.begin_page(17, &begin),
    )
    .unwrap();
    require_calls("source.cancel_page", &["ch_source"], || {
        s.cancel_page(17, &ticket)
    })
    .unwrap();
    require_calls("source.page", &["ch_source"], || s.page(17, 5, &[])).unwrap_err();
    let result = require_calls(
        "source.apply",
        &["ch_batch_schema", "ch_applied", "ch_record_schema"],
        || applied(s.apply(17, &batch, true, &mut false)),
    );
    result.1.unwrap().unwrap();
    let mut invalid = Vec::new();
    frame(
        Batch {
            source: 1,
            seq: 1,
            state: SourceState::Keep,
            durability: Durability::Strict,
            deltas: vec![Delta {
                collection: 999,
                edit: DeltaEdit::Remove(vec![Value::Unsigned(1)]),
            }],
        },
        &mut invalid,
    );
    require_calls(
        "source.repeated",
        &["ch_batch_schema", "ch_apply", "ch_reply"],
        || applied(s.apply(17, &invalid, false, &mut false)),
    )
    .1
    .unwrap()
    .unwrap();
    require_calls(
        "source.apply_with_schema",
        &["ch_batch_schema", "ch_applied"],
        || source::custom(&schema::SCHEMA, &batch),
    );
    let ticket = decode::<Ticket>(&schema::SCHEMA, &ticket).unwrap();
    require_calls("source.frame", &["ch_record_schema"], || {
        source::frame(&schema::SCHEMA, &ticket)
    })
    .unwrap();
    require_calls("source.error", &["ch_reason"], || source::error(49));
    require_calls("source.error_again", &["ch_reason"], || source::error(49));
    let mut v = view::ViewPort::default();
    let demand = encode(
        &schema::SCHEMA,
        &Demand {
            collection: 1,
            prefix: vec![],
            anchor: Anchor::Start,
            before: 1,
            after: 2,
            velocity_rows_per_second: 0.0,
        },
    )
    .unwrap();
    require_calls("view.read", &["ch_view", "ch_view_finish"], || {
        v.read(s.engine(), 17, 7, &demand)
    })
    .unwrap();
    assert_ne!(require_calls("view.lease", &["ch_lease"], || v.lease()), 0);
    require_calls("view.take", &["ch_take", "ch_view_finish"], || {
        v.take(s.engine())
    })
    .unwrap();
    require_calls("source.end_grant", &["ch_lifetime"], || s.end_grant(17));
    let _ = require_calls("source.reclaim", &["ch_lifetime"], || s.reclaim());
    let big =
        exact_store_api::Batch::new([exact_store_api::Operation::Put(vec![1], vec![0; 1 << 20])])
            .unwrap();
    assert!(require_calls(
        "source.batch_price",
        &["ch_price", "ch_batch_result"],
        || source::batch_price(&big, &std::cell::Cell::default())
    )
    .is_err());
    require_calls("queue.price", &["ch_price"], || {
        queue::price([(1, 2)].into_iter())
    })
    .unwrap();
    let mut q: queue::Queue<u32> =
        require_calls("queue.default", &["create"], queue::Queue::default);
    require_calls("queue.push", &["push"], || {
        q.push(queue::Request {
            kind: queue::Kind::Read,
            ticket: 19,
            bytes: vec![42],
        })
    });
    require_calls("queue.settle", &["control"], || q.settle());
    let step = require_calls("queue.step", &["drive", "packet", "copy", "ticket"], || {
        q.step(&mut ReadStore)
    });
    assert_eq!(step, queue::Step::Reply(19, 42));
}
