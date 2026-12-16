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
    require_calls(
        "source.read",
        &["ch_read", "ch_schema", "ch_record_schema"],
        || s.read(0, &id),
    )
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
        &["ch_source", "ch_schema", "ch_record_schema"],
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
        &[
            "ch_schema",
            "ch_batch_schema",
            "ch_applied",
            "ch_record_schema",
        ],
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
    require_calls("source.frame", &["ch_schema", "ch_record_schema"], || {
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

// Change one successful ABI result at a time, then observe the public
// answer or the next operation on the returned state. Fixtures are fresh
// on every invocation, including the stock run.
thread_local! {
    static STOCK: std::cell::RefCell<Option<Box<dyn std::any::Any>>> = const { std::cell::RefCell::new(None) };
    static FAULT: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
}
fn fault(name: &str) -> bool {
    FAULT.with(|v| v.get() == name)
}
fn discard(names: &str) -> bool {
    !fault("")
        && names
            .split_whitespace()
            .any(|name| std::env::args().nth(2).as_deref() == Some(name))
}
fn clean<T>(f: impl FnOnce() -> T) -> T {
    FAULT.with(|v| {
        let saved = v.replace("");
        let result = f();
        v.set(saved);
        result
    })
}
fn stock_answer<T: Clone + 'static>() -> T {
    STOCK.with(|v| {
        v.borrow()
            .as_ref()
            .unwrap()
            .downcast_ref::<T>()
            .unwrap()
            .clone()
    })
}
fn stock_ticket() -> u32 {
    STOCK.with(|v| {
        let stock = v.borrow();
        let steps = stock
            .as_ref()
            .unwrap()
            .downcast_ref::<[queue::Step<u32>; 2]>()
            .unwrap();
        if let queue::Step::Reply(ticket, _) = steps[0] {
            ticket
        } else {
            unreachable!()
        }
    })
}
fn stock_apply() -> Applied<source::Answer> {
    let (tag, reply, packet): (u8, Option<source::Answer>, Option<usize>) = stock_answer();
    match tag {
        0 => Applied::Deferred,
        1 => Applied::Busy(reply.unwrap()),
        _ => Applied::Answer {
            reply: reply.unwrap(),
            packet,
        },
    }
}
fn effect<T: std::fmt::Debug + PartialEq + 'static>(
    method: &'static str,
    binding: &'static str,
    stock: T,
    f: impl Fn() -> T,
) {
    let discard = std::env::args().nth(2);
    if discard
        .as_deref()
        .is_some_and(|s| s != method && !(s == "B1" && method == "source.read"))
    {
        return;
    }
    assert_eq!(f(), stock, "unmodified {method}");
    STOCK.with(|v| *v.borrow_mut() = Some(Box::new(stock)));
    FAULT.with(|v| v.set(binding));
    let answer = f();
    FAULT.with(|v| v.set(""));
    let expected = STOCK.with(|v| v.take().unwrap().downcast::<T>().unwrap());
    assert_ne!(answer, *expected, "discarded K output in {method}");
    println!("[{method:?},{binding:?}]");
}

fn effects() {
    assert_eq!(source::capacity(1 << 31, 1 << 31), u32::MAX as usize);
    assert_eq!(
        source::capacity(u32::MAX as usize - 511, 512),
        u32::MAX as usize
    );
    let (coverage, begin, batch) = requests();
    let id = 1u32.to_be_bytes();
    let mut lookup = id.to_vec();
    vec![Value::Unsigned(1)].write(&mut lookup).unwrap();
    let rust = || original::Source::open(store()).unwrap();
    let port = || source::Source::open(store()).unwrap();
    effect(
        "source.open",
        "open",
        original::Source::open(store()).err(),
        || source::Source::open(store()).err(),
    );
    effect(
        "source.read",
        "ch_record_schema",
        rust().read(0, &id),
        || port().read(0, &id),
    );
    effect("source.lookup", "ch_bare", rust().read(1, &lookup), || {
        port().read(1, &lookup)
    });
    effect(
        "source.coverage",
        "ch_bare",
        rust().coverage(&coverage),
        || port().coverage(&coverage),
    );
    effect(
        "source.begin_page",
        "ch_record_schema",
        rust().begin_page(17, &begin),
        || port().begin_page(17, &begin),
    );
    effect(
        "source.page",
        "ch_record_schema",
        rust().begin_page(17, &begin).map(Some),
        || port().page(17, 5, &begin),
    );
    let raw = rust().begin_page(17, &begin).unwrap();
    let ticket = decode::<Ticket>(&schema::SCHEMA, &raw).unwrap();
    effect("source.frame", "ch_record_schema", Ok(raw.clone()), || {
        source::frame(&schema::SCHEMA, &ticket)
    });
    effect("source.frame_catalog", "ch_schema", Ok(raw), || {
        source::frame(&schema::SCHEMA, &ticket)
    });
    for end in [false, true] {
        let mut r = rust();
        let t = r.begin_page(17, &begin).unwrap();
        if end {
            r.end_grant(17);
        }
        let (entry, change) = if end {
            ("source.end_grant", "end")
        } else {
            ("source.cancel_page", "cancel")
        };
        effect(entry, change, r.cancel_page(17, &t), || {
            let mut s = port();
            let t = s.begin_page(17, &begin).unwrap();
            if end {
                s.end_grant(17);
            }
            s.cancel_page(17, &t)
        });
    }
    effect("source.reclaim", "reclaim", rust().reclaim(), || {
        port().reclaim()
    });
    effect(
        "source.apply",
        "ch_record_schema",
        applied(rust().apply(17, &batch, true, &mut false)),
        || applied(port().apply(17, &batch, true, &mut false)),
    );
    effect(
        "source.apply_catalog",
        "ch_schema",
        applied(rust().apply(17, &batch, true, &mut false)),
        || applied(port().apply(17, &batch, true, &mut false)),
    );
    effect(
        "source.apply_with_schema",
        "ch_record_schema",
        applied(original::custom(&schema::SCHEMA, &batch)),
        || applied(source::custom(&schema::SCHEMA, &batch)),
    );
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
    let mut r = rust();
    r.apply(17, &batch, false, &mut false);
    effect(
        "source.repeated",
        "ch_reply",
        applied(r.apply(17, &invalid, false, &mut false)),
        || {
            let mut s = port();
            s.apply(17, &batch, false, &mut false);
            applied(s.apply(17, &invalid, false, &mut false))
        },
    );
    effect(
        "source.error",
        "ch_reason",
        "encode the view size refusal",
        || source::error(49),
    );
    effect(
        "source.error_again",
        "ch_reason",
        "encode the view size refusal",
        || source::error(49),
    );
    let big =
        exact_store_api::Batch::new([exact_store_api::Operation::Put(vec![1], vec![0; 1 << 20])])
            .unwrap();
    let expected = stock::queue::price([(1, 1 << 20)]).unwrap_err();
    effect(
        "source.batch_price",
        "ch_batch_result",
        expected.actual as u64,
        || {
            let c = std::cell::Cell::default();
            assert!(source::batch_price(&big, &c).is_err());
            match c.take() {
                source::Commit::Oversize(size) => size.actual,
                _ => unreachable!(),
            }
        },
    );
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
    let mut v = original_view::ViewPort::default();
    let mut r = rust();
    let reply = v.read(r.engine(), 17, 7, &demand);
    effect("view.read", "receipt", reply, || {
        view::ViewPort::default().read(port().engine(), 17, 7, &demand)
    });
    effect("view.lease", "ch_lease", v.lease(), || {
        let mut v = view::ViewPort::default();
        v.read(port().engine(), 17, 7, &demand).unwrap();
        v.lease()
    });
    effect("view.take", "take", v.take(r.engine()), || {
        let mut s = port();
        let mut v = view::ViewPort::default();
        v.read(s.engine(), 17, 7, &demand).unwrap();
        v.take(s.engine())
    });
    effect(
        "queue.price",
        "ch_price",
        stock::queue::price([(1, 2)]).unwrap().packet,
        || queue::price([(1, 2)]).unwrap().packet,
    );
    macro_rules! steps {
        ($q:expr,$method:expr) => {{
            let mut q = $q;
            if $method == "control" {
                q.settle();
            }
            if matches!($method, "push" | "ticket") {
                q.push(queue::Request {
                    kind: queue::Kind::Read,
                    ticket: 19,
                    bytes: vec![42],
                });
            }
            [q.step(&mut ReadStore), q.step(&mut ReadStore)]
        }};
    }
    for (method, binding) in [
        ("queue.default", "create"),
        ("queue.push", "push"),
        ("queue.settle", "control"),
        ("queue.step", "ticket"),
    ] {
        effect(
            method,
            binding,
            steps!(stock::queue::Queue::default(), binding),
            || steps!(queue::Queue::default(), binding),
        );
    }
}
