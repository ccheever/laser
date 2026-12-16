pub(super) fn describe(s: &Selection) -> String {
    match s {
        Selection::Mounted(m) => parts::text(
            [
                m.node.test_id.as_deref().unwrap_or_default(),
                &m.place.file,
                &m.source_revision,
            ],
            |slot, dst| {
                k::ses_inspect_describe(
                    0,
                    0,
                    m.node.node.unwrap_or_default(),
                    m.node.test_id.is_some(),
                    &slot[0],
                    &slot[1],
                    m.place.start,
                    m.place.end,
                    &slot[2],
                    b"",
                    m.presented_revision,
                    dst,
                )
            },
        ),
        Selection::Absent { reason } => {
            inspect_string(|dst| k::ses_inspect_absent(*reason as u32, 1, b"", dst))
        }
        Selection::Stale(v) => {
            parts::text([&v.file, &v.from_revision, &v.to_revision], |slot, dst| {
                k::ses_inspect_describe(
                    2,
                    v.reason as u32,
                    0,
                    false,
                    b"",
                    &slot[0],
                    0,
                    0,
                    &slot[1],
                    &slot[2],
                    0,
                    dst,
                )
            })
        }
    }
}

fn target_query(r: &Request) -> Result<(String, Target), Diagnostic> {
    let point = r.string("point");
    let target = r.target.as_deref();

    let q = k::ses_select(
        r.host.unwrap_or_default().as_bytes(),
        target.unwrap_or_default().as_bytes(),
        point.unwrap_or_default().as_bytes(),
        target.is_some(),
        point.is_some(),
    )
    .unwrap();
    let name = target.or(point).unwrap_or_default().to_owned();
    let chosen = match q.tag {
        0 => Target::TestId(name.clone()),
        1 => Target::Node(q.x as u32),
        2 => Target::Point([f64::from_bits(q.x), f64::from_bits(q.y)]),
        tag => {
            return Err(explained(
                ids::SESSION_REFUSED,
                inspect_string(|dst| k::ses_inspect_target_error(tag, dst)),
            ))
        }
    };
    Ok((name, chosen))
}
