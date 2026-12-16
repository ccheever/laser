fn options(args: &[String]) -> Result<[Option<&str>; 3], String> {
    if bypass("options") {
        return Err("bypass".into());
    }
    let mut text = vec![];
    let words: Vec<_> = args.iter().map(|s| put(&mut text, s)).collect();
    let mut out = [u32::MAX; 3];
    let msg = written(|dst| ffi::lo_defects_options(&words, &text, &mut out, dst).unwrap());
    if !msg.is_empty() {
        return Err(msg);
    }
    Ok(out.map(|i| args.get(i as usize).map(String::as_str)))
}

fn selected(
    table: &Table,
    platform: Option<&str>,
    id: Option<&str>,
    wrapper: bool,
) -> Vec<[u32; 2]> {
    if bypass("select") {
        return vec![];
    }
    let (words, mut text) = pack(&table.defect);
    let p = platform.map_or(u64::MAX, |s| put(&mut text, s));
    let i = id.map_or(u64::MAX, |s| put(&mut text, s));
    let mut out = vec![0; 2 * table.defect.len()];
    let count = ffi::lo_defects_select(&words, &text, p, i, wrapper, &mut out).unwrap();
    out[..count as usize * 2]
        .chunks_exact(2)
        .map(|p| [p[0], p[1]])
        .collect()
}

// The candidate lookup borrows only catalog IDs. All unused fields are empty.
fn candidate<'a>(units: &'a Units, row: &Defect, wrapper: bool) -> Result<&'a Unit, String> {
    if bypass("candidate") {
        return Err("bypass".into());
    }
    let mut text = vec![];
    let mut catalog = vec![units.units.len() as u64, 0, 0, 0, 0];
    for u in &units.units {
        let mut words = [0; 28];
        words[0] = put(&mut text, &u.id);
        words[1] = u64::MAX;
        words[3..12].fill(u64::MAX);
        words[16] = u64::MAX;
        words[27] = u32::MAX.into();
        catalog.extend(words);
    }
    let mut index = [u32::MAX];
    let msg = written(|dst| {
        ffi::lo_defects_candidate(
            &catalog,
            &text,
            row.unit.as_bytes(),
            wrapper,
            &mut index,
            dst,
        )
        .unwrap()
    });
    units.units.get(index[0] as usize).ok_or(msg)
}

pub(super) fn wrapper_run_allowance(
    root: &Path,
    units: &Units,
    platform: &str,
    recorded: &Timings,
) -> Option<Duration> {
    if bypass("allowance") {
        return None;
    }
    let data = fs::read_to_string(root.join(TABLE)).ok()?;
    let table: Table = decode(&data).ok()?;
    let selected = selected(&table, Some(platform), None, true);
    let mut prices = vec![];
    for &[index, _] in &selected {
        let Ok(unit) = candidate(units, &table.defect[index as usize], true) else {
            continue;
        };
        let cmd = super::Command {
            units: vec![unit.id.clone()],
            command: crate::gate::text(unit),
            ..Default::default()
        };
        let limits = Limits::for_row(&cmd, Some(unit), recorded);
        prices.extend([
            limits.run.as_secs(),
            limits.run.subsec_nanos().into(),
            limits.prepare.as_secs(),
            limits.prepare.subsec_nanos().into(),
            (!unit.requires.is_empty()).into(),
            timings::identity((), Some(unit)).1.is_some().into(),
        ]);
    }
    let mut duration = [0; 2];
    match ffi::lo_defects_allowance(selected.len().try_into().unwrap(), &prices, &mut duration)
        .unwrap()
    {
        0 => None,
        1 => Some(Duration::new(duration[0], duration[1] as u32)),
        3 => panic!("overflow when adding durations"),
        _ => unreachable!(),
    }
}
