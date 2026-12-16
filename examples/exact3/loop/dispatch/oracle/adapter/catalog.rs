// Project the fields needed from the units catalog. Absent numeric fields
// are distinguished by their presence bits, including an exit code of 0.
fn put(text: &mut Vec<u8>, s: &str) -> u64 {
    let word = (u32::try_from(text.len()).unwrap() as u64) << 32 | s.len() as u64;
    text.extend_from_slice(s.as_bytes());
    word
}

fn catalog(units: &crate::units::Units) -> (Vec<u64>, Vec<u8>) {
    let mut text=vec![];
    let mut labels=vec![];
    let mut rows=vec![units.units.len() as u64,0,0,0,0];
    for u in &units.units {
        let a=u.awaited.as_ref();
        for part in [Some(u.id.as_str()),u.source.as_deref(),Some(&u.check),u.prepare.as_deref(),
            u.build_prepare.as_deref(),u.tool_build.as_deref(),u.publishes.as_deref(),
            u.builds.as_deref(),u.package.as_deref(),a.map(|v|v.reason.as_str()),
            a.map(|v|v.until.as_str()),a.and_then(|v|v.diagnostic.as_deref())] {
            rows.push(part.map_or(u64::MAX, |s|put(&mut text,s)));
        }
        for list in [&u.exclusive,&u.prebuilt,&u.paths,&u.requires] {
            rows.push((labels.len() as u64)<<32 | list.len() as u64);
            for s in list { labels.push(put(&mut text,s)); }
        }
        let values=[u.hourly_seconds.map(f64::to_bits),u.budget_ms,u.linux_budget_ms,u.measured_ms,
            u.max_format_files.map(|n|n as u64),u.simulator_slots.map(|n|n as u64),
            u.unavailable_exit.map(|n|n as i64 as u64)];
        rows.push(u64::MAX);
        rows.extend(values.map(|x|x.unwrap_or_default()));
        rows.push(values.iter().enumerate().fold(0,|m,(i,v)|m|((v.is_some() as u64)<<i)));
        rows.push((u.quiet as u64)<<2 | (u.daily as u64)<<3 | (u.warm as u64)<<4);
        rows.push(1+u.gate() as u64);
        rows.push(u.platform.map_or(u32::MAX as u64,|p|p as u64));
    }
    rows[3]=labels.len() as u64;
    rows.extend(labels);
    (rows,text)
}
