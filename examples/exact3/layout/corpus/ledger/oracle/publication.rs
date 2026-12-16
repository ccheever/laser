pub fn verify() -> Result<(), String> {
    let mut state = [0; 6];
    let mut failures = Vec::new();
    let mut live = None;
    let mut stored = String::new();
    let mut clusters = String::new();
    let mut notes = [0; 4];
    let mut used = 0;
    let mut failed = false;
    loop {
        let sequence = state[0];
        let op = crate::lc::lc_ledger_verify(&mut state, sequence, failed).unwrap();
        if op == 9 {
            return if state[4] == 0 {
                Ok(())
            } else {
                failures.truncate(used);
                Err(String::from_utf8(failures).unwrap())
            };
        }
        let corpus = CORPORA[state[2] as usize];
        let set = Set::BOTH[state[3] as usize];
        let result = match op {
            1 => {
                live = None;
                run(corpus).map(|v| live = Some(v))
            }
            2 => fs::read_to_string(data_path(&corpus.file(path(set))))
                .map(|s| stored = s)
                .map_err(|e| e.to_string()),
            3 => matched_seeds(corpus, set, &stored).and_then(|before| {
                crate::lc_ledger::check_floor(
                    set,
                    &before,
                    &live.as_ref().unwrap()[set as usize].matched,
                    false,
                )
            }),
            4 => match ledger_difference(&stored, &live.as_ref().unwrap()[set as usize].ledger) {
                Some(diff) => Err(diff),
                None => Ok(()),
            },
            5 => fs::read_to_string(data_path(&corpus.file("development-clusters.tsv")))
                .map(|s| clusters = s)
                .map_err(|e| e.to_string()),
            6 => crate::reduce::verify_clusters(corpus, &clusters, &stored),
            7 => crate::representatives::verify(corpus, &clusters).map(drop),
            _ => panic!("invalid verify action {op}"),
        };
        failed = result.is_err();
        used = crate::lc_ledger::notice(
            op,
            set,
            result.as_ref().err().map(String::as_str),
            &mut notes,
            &mut failures,
        );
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
        let temp =
            || file().with_extension(crate::lc_ledger::io_message(0, std::process::id(), "", ""));
        let failure_text = |path: &std::path::Path, e: std::io::Error| {
            crate::lc_ledger::io_message(op as u32, 0, &path.to_string_lossy(), &e.to_string())
        };
        let write = |e| failure_text(&file(), e);
        let reply = match op {
            1 => run(corpora[i]).map(|v| runs.push(v)),
            8 => fs::File::open(&directory)
                .map(|f| lock = Some(f))
                .map_err(|e| failure_text(&directory, e)),
            14 => lock
                .as_ref()
                .unwrap()
                .lock()
                .map_err(|e| failure_text(&directory, e)),
            2 => fs::read_to_string(file())
                .map(|s| stored = s)
                .map_err(write),
            3 => matched_seeds(corpora[i], set, &stored).and_then(|before| {
                crate::lc_ledger::check_floor(set, &before, &runs[i][j].matched, true)
            }),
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
