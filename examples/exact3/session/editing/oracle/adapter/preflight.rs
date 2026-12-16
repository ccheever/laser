pub(crate) fn check_target<'a>(
    app: &Path,
    target: StyleTarget<'_>,
    property: &str,
    value: impl Into<StyleChange<&'a str>>,
    host: Option<&str>,
) -> Result<Edit, Refusal> {
    let mut input = Some((target, value));
    let mut previous = 0;
    let mut candidate = None;
    let mut refusal = None;
    let mut error = None;
    loop {
        previous = k::ses_edit_preflight(previous, refusal.is_some() || error.is_some()).unwrap();
        match previous {
            1 => {
                let (target, value) = input.take().unwrap();
                match locate_in_with(app, target, property, value, &[], None, host) {
                    Ok(edit) => candidate = Some(edit),
                    Err(reason) => refusal = Some(reason),
                }
            }
            2 => refusal = candidate.as_ref().unwrap().entry_only().err(),
            3 => {
                error = compile(candidate.as_ref().unwrap(), false, |entry, texts| {
                    let mut session = contract::CompileSession::new();
                    session.set_contract_overlays(texts);
                    session.compile_path(entry)
                })
                .err()
            }
            4 => refusal = Some(compile_refusal(error.take().unwrap(), app, host)),
            5 => return Err(refusal.unwrap()),
            6 => return Ok(candidate.unwrap()),
            _ => unreachable!(),
        }
    }
}

pub(crate) fn locate<'a>(
    app: &Path,
    target: StyleTarget<'_>,
    property: &str,
    value: impl Into<StyleChange<&'a str>>,
    in_place: bool,
) -> Result<Edit, Refusal> {
    let clock = edit_timer_start(0, in_place);
    let result = locate_in_with(app, target, property, value, &[], None, None);
    edit_timer_end(
        0,
        clock,
        result.is_ok(),
        result.as_ref().map_or("", |edit| edit.after.as_str()),
    );
    result
}
