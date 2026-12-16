fn board(r: &Request) -> Result<(BoardOp, Option<Bounds>), Diagnostic> {
    let integer = |name| match r.args.get(name) {
        Some(Some(exact_op::Arg::Integer(n))) => Some(*n as u64),
        _ => None,
    };
    let string = |name| match r.args.get(name) {
        Some(Some(exact_op::Arg::String(s))) => Some(s.as_str()),
        _ => None,
    };
    let live = integer("live");
    let refreshes = integer("refreshes");
    let v = k::ses_inspect_studio(
        r.verb.as_bytes(),
        string("input").unwrap_or_default().as_bytes(),
        string("id").is_some(),
        string("text").is_some(),
        live.is_some(),
        refreshes.is_some(),
        live.unwrap_or_default(),
        refreshes.unwrap_or_default(),
        integer("wait").unwrap_or_default(),
    )
    .unwrap();
    let op = match v.op {
        0 => {
            let bytes =
                std::fs::read(r.cwd.join(target(r))).map_err(|e| internal(&e.to_string()))?;
            BoardOp::Declare(serde_json::from_slice(&bytes).map_err(|e| internal(&e.to_string()))?)
        }
        1 => BoardOp::Select(target(r).into()),
        2 => BoardOp::Deselect(target(r).into()),
        3 => BoardOp::Input {
            scenario: target(r).into(),
            input: match v.input {
                0 => Input::Press(string("id").unwrap().into()),
                1 => Input::Type {
                    test_id: string("id").unwrap().into(),
                    text: string("text").unwrap().into(),
                },
                2 => Input::Back,
                _ => unreachable!(),
            },
        },
        4 => BoardOp::Edit {
            token: target(r).into(),
            value: string("value").unwrap_or_default().into(),
        },
        5 => BoardOp::Tick { wait_ms: v.wait_ms },
        6 => BoardOp::Read,
        8 => {
            return Err(explained(
                ids::SESSION_CONFLICTING_ARGUMENTS,
                inspect_string(k::ses_inspect_board_error),
            ))
        }
        _ => unreachable!(),
    };
    Ok((
        op,
        (v.bounded != 0).then_some(Bounds {
            live: v.live as usize,
            refreshes: v.refreshes as usize,
        }),
    ))
}
