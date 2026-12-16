pub fn verify() -> Result<(), String> {
    let mut state = [0; 6];
    let mut failures = Vec::new();
    let mut live = None;
    let mut stored = String::new();
    let mut clusters = String::new();
    let mut first = 0;
    let mut failed = false;
    loop {
        let sequence = state[0];
        let op = crate::lc::lc_ledger_verify(&mut state, sequence, failed).unwrap();
        if op == 9 {
            return if state[4] == 0 {
                Ok(())
            } else {
                Err(failures.join("\n"))
            };
        }
        let corpus = CORPORA[state[2] as usize];
        let set = Set::BOTH[state[3] as usize];
        let result = match op {
            1 => {
                first = failures.len();
                live = None;
                run(corpus).map(|v| live = Some(v))
            }
            2 => fs::read_to_string(data_path(&corpus.file(path(set))))
                .map(|s| stored = s)
                .map_err(|e| format!("read ledger: {e}")),
            3 => matched_seeds(corpus, set, &stored).and_then(|before| {
                check_floor(
                    set,
                    &before,
                    &live.as_ref().unwrap()[set as usize].matched,
                    false,
                )
            }),
            4 => match ledger_difference(&stored, &live.as_ref().unwrap()[set as usize].ledger) {
                Some(diff) => Err(format!("{} ledger changed\n{diff}", set.name())),
                None => Ok(()),
            },
            5 => fs::read_to_string(data_path(&corpus.file("development-clusters.tsv")))
                .map(|s| clusters = s)
                .map_err(|e| format!("read clusters: {e}")),
            6 => crate::reduce::verify_clusters(corpus, &clusters, &stored),
            7 => crate::representatives::verify(corpus, &clusters).map(drop),
            _ => panic!("invalid verify action {op}"),
        };
        failed = result.is_err();
        if let Err(e) = result {
            if matches!(op, 1 | 2 | 5) {
                failures.truncate(first);
            }
            failures.push(e);
        }
    }
}

pub fn refresh(corpora: &[Corpus]) -> Result<(), String> {
    let mut state = [0; 6];
    let mut failure = None;
    let mut runs = Vec::new();
    let mut lock = None;
    let directory = data_path("");
    let mut stored = String::new();
    let mut error = 0;
    loop {
        let seq = state[0];
        let op =
            crate::lc::lc_ledger_refresh(&mut state, corpora.len().try_into().unwrap(), seq, error)
                .unwrap();
        let i = state[2] as usize;
        let j = state[3] as usize;
        let set = Set::BOTH[j];
        let file = || data_path(&corpora[i].file(path(set)));
        let temp = || file().with_extension(format!("tmp-{}", std::process::id()));
        let write = |e| format!("write {}: {e}", file().display());
        let reply = match op {
            1 => run(corpora[i]).map(|v| runs.push(v)),
            8 => fs::File::open(&directory)
                .map(|f| lock = Some(f))
                .map_err(|e| format!("open {}: {e}", directory.display())),
            14 => lock
                .as_ref()
                .unwrap()
                .lock()
                .map_err(|e| format!("lock {}: {e}", directory.display())),
            2 => fs::read_to_string(file()).map(|s| stored = s).map_err(|e| {
                format!(
                    "read {}: {e}; a refresh needs the floor it replaces",
                    file().display()
                )
            }),
            3 => matched_seeds(corpora[i], set, &stored)
                .and_then(|before| check_floor(set, &before, &runs[i][j].matched, true)),
            10 => fs::write(temp(), &runs[i][j].ledger).map_err(write),
            11 => fs::rename(temp(), file()).map_err(write),
            12 => fs::remove_file(temp()).map_err(write),
            9 => {
                return if state[5] == 0 {
                    Ok(())
                } else {
                    Err(failure.unwrap())
                };
            }
            _ => panic!("invalid refresh action {op}"),
        };
        error = u32::from(reply.is_err());
        if let Err(e) = reply {
            failure.get_or_insert(e);
        }
    }
}
