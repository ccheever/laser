pub fn judge(meta: &Meta, run: &Run) -> State {
    let (phase, expect) = meta
        .negative
        .as_ref()
        .map_or((0, ""), |n| (n.phase as u32 + 1, n.name.as_str()));
    let (end, actual, name, detail, at) = match &run.end {
        End::Completed => (0, 0, None, "", None),
        End::Refused(Refused::Error {
            phase,
            name,
            detail,
            at,
        }) => (
            1,
            *phase as u32 + 1,
            Some(name.as_str()),
            detail.as_str(),
            *at,
        ),
        End::Refused(Refused::Unsupported { code, detail, at }) => {
            (2, 0, Some(code.as_str()), detail.as_str(), *at)
        }
        End::Trapped(why) => (3, 0, None, why.as_str(), None),
        End::RunRefused(code, detail) => (4, 0, Some(code.as_str()), detail.as_str(), None),
        End::Threw { name, message } => (5, 0, name.as_deref(), message.as_str(), None),
    };
    let log = run.printed.as_deref().unwrap_or("");
    let (builtin, offset) = run.called.map_or(("", 0), |c| (c.name, c.printed));
    let mut buf = vec![
        0;
        128 + detail.len()
            + name.unwrap_or("").len()
            + log.len()
            + expect.len()
            + builtin.len()
    ];
    let result = crate::ffi::t262_judge(
        phase,
        expect.as_bytes(),
        meta.flag("raw"),
        meta.flag("async"),
        end,
        actual,
        name.is_some(),
        name.unwrap_or("").as_bytes(),
        detail.as_bytes(),
        at.is_some(),
        at.unwrap_or(0) as u64,
        run.test_start as u64,
        run.printed.is_some(),
        log.as_bytes(),
        run.called.is_some(),
        builtin.as_bytes(),
        offset as u64,
        &mut buf,
    )
    .unwrap();
    let n = result as u32 as usize;
    assert!(n <= buf.len());
    buf.truncate(n);
    match result >> 32 {
        0 => State::Passed,
        2 => State::Failed(String::from_utf8(buf).unwrap()),
        3 => State::Refused(name.unwrap().into(), detail.into()),
        4 => State::Trapped(detail.into()),
        6 => State::Unsupported(String::from_utf8(buf).unwrap()),
        _ => unreachable!(),
    }
}
