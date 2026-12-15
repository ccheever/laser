pub(super) fn lo_chain(
    command: &str,
    bun: bool,
    mut check: impl FnMut(&LoStep, Option<&String>) -> bool,
) -> bool {
    use super::lo_port::ffi;
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("chain") {
        return false;
    }
    let mut steps = Vec::new();
    let mut text = Vec::new();
    let mut rows = Vec::new();
    let mut words = Vec::new();
    let mut action = 0;
    loop {
        let reply =
            ffi::lo_units_chain(bun, action, command.as_bytes(), &rows, &words, &text).unwrap();
        match reply {
            0 => return false,
            1 => return true,
            2 => {
                assert_eq!(action, 0);
                if let Some(parsed) = lo_parse(command) {
                    steps = parsed;
                    let mut span = |word: &String| {
                        let key = (text.len() as u64) << 32 | word.len() as u64;
                        text.extend_from_slice(word.as_bytes());
                        key
                    };
                    for step in &steps {
                        rows.push(step.joined.as_ref().map_or(u64::MAX, &mut span));
                        rows.push((words.len() as u64) << 32 | step.words.len() as u64);
                        words.extend(step.words.iter().map(&mut span));
                    }
                    action = 2;
                } else {
                    action = 3
                }
            }
            token => {
                let step = &steps[(token >> 32) as usize - 1];
                let index = token as u32 as usize;
                let file = (index != 0).then(|| &step.words[index]);
                action = if check(step, file) { token } else { 1 };
            }
        }
    }
}

#[cfg(test)]
pub(super) fn lo_chain_contract() {
    let mut files = vec![];
    assert!(lo_chain("x | env bun test a b", true, |_, file| {
        files.push(file.unwrap().clone());
        true
    }));
    assert_eq!(files, ["a", "b"]);
    let mut count = 0;
    assert!(!lo_chain("x && y || z", false, |_, _| {
        count += 1;
        true
    }));
    assert_eq!(count, 2);
}
