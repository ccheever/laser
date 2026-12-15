// Appended to the private stock fault module in the oracle workspace only.
#[test]
fn fh_core_fault_vectors() {
    use std::io::Write;
    let mut out = fs::File::create(std::env::var_os("FH_FAULT_TRACE").unwrap()).unwrap();
    let calls = [
        Call::Inventory,
        Call::Allowance,
        Call::Create,
        Call::DirectorySync,
        Call::Len,
        Call::Read,
        Call::Write,
        Call::Truncate,
        Call::Flush,
        Call::LeaseReleased,
    ];
    let status = |e| match e {
        None => 0,
        Some(Refusal::ShortRead) => 2,
        Some(Refusal::NoSpace) => 3,
        Some(Refusal::Host(s)) if s == "injected file call failure" => 4,
        other => panic!("{other:?}"),
    };
    for kind in [Kind::Failed, Kind::Short, Kind::NoSpace, Kind::Tear] {
        for call in calls {
            writeln!(
                out,
                "match {} {} {} {}",
                kind as u32 + 1,
                call as u32,
                u8::from(kind.calls(call)),
                status(Some(kind.refusal()))
            )
            .unwrap();
        }
    }
    for seed in [
        None,
        Some((1, Kind::Tear)),
        Some((1, Kind::Failed)),
        Some((2, Kind::Tear)),
    ] {
        for at in [0, 1, 25, 510, 511, 512, 513, 1023, 1024] {
            for len in [0, 1, 2, 511, 512, 513, 770, 1024, 4097] {
                let f = Fault(Rc::new(RefCell::new(Trace {
                    seed,
                    ..Trace::default()
                })));
                f.create(1);
                let bytes = vec![7; len];
                let (visible, err) = f.write(1, at, &bytes);
                let n = visible.len();
                let t = f.0.borrow();
                let (idx, kind) = seed.map_or((0, 0), |(i, k)| (i, k as u32 + 1));
                writeln!(
                    out,
                    "fault {kind} {idx} {at} {len} {} {} {} {} {}",
                    status(err),
                    n,
                    t.calls.len(),
                    u8::from(t.injected),
                    t.torn_bytes
                )
                .unwrap();
            }
        }
    }
}
