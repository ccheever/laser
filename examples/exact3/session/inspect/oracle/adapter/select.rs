pub(super) fn describe(s: &Selection) -> String {
    inspect_string(|dst| match s {
        Selection::Mounted(m) => k::ses_inspect_describe(
            0,
            0,
            m.node.node.unwrap_or_default(),
            m.node.test_id.is_some(),
            m.node.test_id.as_deref().unwrap_or_default().as_bytes(),
            m.place.file.as_bytes(),
            m.place.start,
            m.place.end,
            m.source_revision.as_bytes(),
            b"",
            m.presented_revision,
            dst,
        ),
        Selection::Absent { reason } => k::ses_inspect_absent(*reason as u32, 1, b"", dst),
        Selection::Stale(v) => k::ses_inspect_describe(
            2,
            v.reason as u32,
            0,
            false,
            b"",
            v.file.as_bytes(),
            0,
            0,
            v.from_revision.as_bytes(),
            v.to_revision.as_bytes(),
            0,
            dst,
        ),
    })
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
