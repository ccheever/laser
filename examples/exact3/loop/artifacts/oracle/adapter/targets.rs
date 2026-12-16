    let mut text=Vec::new();
    let mut jobs=Vec::new();
    let mut span=|s:&str|{
        let result=(text.len() as u64)<<32|u32::try_from(s.len()).unwrap() as u64;
        text.extend_from_slice(s.as_bytes());
        result
    };
    for tier in super::Tier::EVERY {
        let commands = super::commands_in(&units, platform, tier);
        let layout = super::Dispatch::with_timings(root, &units, &commands, Default::default());
        let pool = layout.early_targets();
        for ((name, job), row) in layout.targets.into_iter().zip(&layout.jobs).zip(commands) {
            jobs.extend([name.as_deref().map_or(u64::MAX,&mut span),job.exclusive.len() as u64,pool.len() as u64,row.units.len() as u64]);
            for s in job.exclusive.iter().chain(&pool).chain(&row.units) {jobs.push(span(s));}
        }
    }
    let mut size=jobs.len().max(2);
    loop {
        let mut pairs=vec![0;size];
        let used=art_abi::lo_artifacts_private_targets(&text,&jobs,&mut pairs).unwrap();
        if used==u32::MAX {size=evidence::grow(size);continue}
        let mut targets=BTreeMap::<String,Vec<String>>::new();
        for pair in pairs[..used as usize].chunks_exact(2) {
            let ids=targets.entry(evidence::unpack(&text,pair[0]).into()).or_default();
            if pair[1]!=u64::MAX {ids.push(evidence::unpack(&text,pair[1]).into())}
        }
        return Ok(targets)
    }
}
