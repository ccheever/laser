fn run(args: &[String]) -> Result<(), String> {
    let (code, id) = lc_ledger::plan(args, cfg!(panic = "unwind"))?;
    let corpora = || {
        if id == u64::MAX {
            ranges::CORPORA
        } else {
            std::slice::from_ref(&ranges::CORPORA[id as usize])
        }
    };
    match code {
        1 => corpora().iter().copied().try_for_each(captures::record),
        2 => captures::rotation()
            .and_then(captures::validate_sample)
            .map(|n| println!("Recaptured {n} documents")),
        3 => ledger::verify(),
        4 => ledger::refresh(corpora()),
        5 => reduce::inspect(id),
        6 => reduce::one(id),
        7 => corpora().iter().copied().try_for_each(reduce::all),
        _ => unreachable!(),
    }
}
