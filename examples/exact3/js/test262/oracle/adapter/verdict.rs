pub fn verdict(runs: Runs, judge: Judge) -> State {
    let made = match runs {
        Ok(m) => m,
        Err(s) => return s,
    };
    let mut state = State::Passed;
    for r in &made.runs {
        state = judge(&made.meta, r);
        if crate::ffi::t262_verdict(made.runs.len() as u32, false, state.index() as u32).unwrap()
            != 0
        {
            return state;
        }
    }
    match crate::ffi::t262_verdict(
        made.runs.len() as u32,
        made.sloppy_dropped,
        state.index() as u32,
    )
    .unwrap()
    {
        7 => State::Failed("the file asks for no run".into()),
        1 => State::PassedStrict,
        0 => State::Passed,
        _ => unreachable!(),
    }
}
