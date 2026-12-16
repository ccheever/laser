fn additions(diff: &str) -> Result<BTreeMap<&str, BTreeMap<usize, &str>>, String> {
    let mut words = vec![0; 48];
    let n = loop {
        match k::lo_checks_additions(diff.as_bytes(), &mut words).unwrap() {
            -1 => return Err("invalid added-line hunk".into()),
            -2 => return Err(format!("{}: use a plain path", super::span(diff, words[0]))),
            -3 => words.resize((words.len()*2).min(u32::MAX as usize), 0),
            n => break usize::try_from(n).unwrap(),
        }
    };
    let mut added = BTreeMap::<_, BTreeMap<_, _>>::new();
    for row in words[..3*n].chunks_exact(3) {
        added.entry(super::span(diff, row[0])).or_default()
            .insert(row[1] as usize, super::span(diff, row[2]));
    }
    Ok(added)
}

fn overlap(swift: bool, text: &str, added: &BTreeSet<usize>) -> Vec<usize> {
    let lines: Vec<_> = added.iter().map(|&l| l as u64).collect();
    let mut hits = vec![0; lines.len()];
    let n = k::lo_checks_format(swift, text.as_bytes(), &lines, &mut hits).unwrap();
    let result: Vec<_> = lines.into_iter().zip(hits)
        .filter_map(|(n, hit)| (hit != 0).then_some(n as usize)).collect();
    assert_eq!(n as usize, result.len());
    result
}
