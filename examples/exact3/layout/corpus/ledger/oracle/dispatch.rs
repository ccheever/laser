fn run(args: &[String]) -> Result<(), String> {
    let plan = lc_ledger::plan(args, cfg!(panic = "unwind"));
    let (action, id) = plan.as_ref().copied().unwrap_or_default();
    let mut reply = plan.map(|_| 0u64);
    let mut state = [0; 4];
    let mut dst = [0; 64];
    loop {
        let n = lc::lc_run(
            action as u32,
            id,
            state[0],
            reply.as_ref().copied().unwrap_or(0),
            reply.is_err(),
            &mut state,
            &mut dst,
        )
        .unwrap();
        assert!(n >= 0);
        let first = state[1] as usize;
        reply = match state[3] {
            1 => captures::record(ranges::CORPORA[first]).map(|_| 0),
            2 => captures::rotation(),
            3 => ledger::verify().map(|_| 0),
            4 => ledger::refresh(&ranges::CORPORA[first..first + state[2] as usize]).map(|_| 0),
            5 => reduce::inspect(id).map(|_| 0),
            6 => reduce::one(id).map(|_| 0),
            7 => reduce::all(ranges::CORPORA[first]).map(|_| 0),
            8 => captures::validate_sample(state[1]).map(|n| n as u64),
            9 => {
                print!("{}", std::str::from_utf8(&dst[..n as usize]).unwrap());
                Ok(0)
            }
            10 => return Ok(()),
            11 => return Err(reply.unwrap_err()),
            _ => unreachable!(),
        }
    }
}
