fn accept(
    seed: u64,
    set: Set,
    tag: u32,
    recovered: bool,
    row: &str,
    reason: &str,
) -> Result<(u32, String), String> {
    let mut disposition = [0];
    let detail = crate::lc_ledger::text(128 + row.len(), |dst| {
        crate::lc::lc_ledger_accept(
            seed,
            set as u32,
            tag,
            recovered,
            row.as_bytes(),
            reason.as_bytes(),
            &mut disposition,
            dst,
        )
        .unwrap()
    });
    if disposition[0] == 3 {
        Err(detail)
    } else {
        Ok((disposition[0], detail))
    }
}
fn run(corpus: Corpus) -> Result<[Replay; 2], String> {
    let stored = load_both(corpus)?;
    let recoverable = recoverable(corpus, &stored);
    let mut ledgers = Vec::new();
    let id = CORPORA.iter().position(|&c| c == corpus).unwrap() as u32;
    for (set, captures) in Set::BOTH.into_iter().zip(stored) {
        let mut summary = Summary::default();
        let mut rows = String::new();
        let mut matches = vec![0; captures.len()];
        for (seed, expected) in captures {
            let document = generate(seed);
            let digest = document_digest(corpus, &document);
            let (action, _) = accept(seed, set, 5, recoverable.contains(&seed), "", "")?;
            if action == 1 {
                summary.push(&document, &digest, None);
                continue;
            }
            let result = read_for(corpus, &document)
                .and_then(|reading| scored(corpus, &digest, &expected, reading));
            let outcome = match result {
                Ok(value) => value,
                Err(error) => return Err(accept(seed, set, 6, false, &error, "").unwrap_err()),
            };
            let (tag, _, reason) = crate::lc_ledger::details(&outcome);
            let (_, line) = accept(seed, set, tag, false, &outcome.row(), reason)?;
            rows.push_str(&line);
            summary.push(&document, &digest, Some(&outcome));
        }
        let output = summary.render(corpus, set);
        println!("{}\n{output}", set.name());
        summary.assert_admission(corpus, set)?;
        let mut count = [0];
        let ledger = crate::lc_ledger::text(output.len() + rows.len() + 128, |dst| {
            crate::lc::lc_ledger_finish(
                id,
                set as u32,
                &summary.rows,
                output.as_bytes(),
                rows.as_bytes(),
                &mut matches,
                &mut count,
                dst,
            )
            .unwrap()
        });
        let matched = matches[..count[0] as usize].iter().copied().collect();
        ledgers.push(Replay { ledger, matched });
    }
    Ok(ledgers.try_into().ok().unwrap())
}
