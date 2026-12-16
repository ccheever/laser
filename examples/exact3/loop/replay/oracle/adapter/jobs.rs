pub(super) fn jobs_with_timings(
    units: &Units, commands: &[Command], recorded: &timings::Timings,
) -> Vec<schedule::Job> {
    let (catalog, mut text, _) = crate::units::lo_report_catalog(units);
    let span = |i:usize,n:usize| (u64::from(u32::try_from(i).unwrap())<<32)|u64::from(u32::try_from(n).unwrap());
    let name=span(text.len(),15);
    text.extend_from_slice(b"build-directory");
    let mut ids=Vec::new();
    let mut ranges=Vec::new();
    for c in commands {
        ranges.push(span(ids.len(),c.units.len()));
        for id in &c.units {
            ids.push(span(text.len(),id.len()));
            text.extend_from_slice(id.as_bytes());
        }
    }
    let mut members=vec![0;ids.len()];
    let mut rows=vec![0;commands.len()*4];
    let grow=|size:usize|size.saturating_mul(2).min(u32::MAX as usize);
    loop {
        let status=super::abi::lo_replay_members(&catalog,&text,&ids,&ranges,&mut rows,&mut members).unwrap();
        if status!=3 {assert_eq!(status,0);break;}
        let next=grow(members.len());
        assert!(next>members.len());
        members.resize(next,0);
    }
    for (c,row) in commands.iter().zip(rows.chunks_exact_mut(4)) {
        let u=units.units.get(row[1] as usize);
        let t=recorded.get(timings::identity(c.command.as_str(),u));
        row[1]=u.is_some_and(artifacts::undeclared) as u64;
        row[2]=t.is_some() as u64;
        row[3]=t.map_or(0, |t|t.seconds.to_bits());
    }
    let pools=[units.pools.simulator as u64,units.pools.browser as u64,units.pools.early_target as u64];
    let n=commands.len();
    let mut jobs=vec![0;n*9];
    let mut pubs=vec![0;n*2];
    let mut names=vec![0;2*n+1];
    let mut edges=vec![0;n+1];
    loop {
        let code=super::abi::lo_replay_jobs(&catalog,&text,&rows,&members,&pools,name,
            &mut jobs,&mut names,&mut pubs,&mut edges).unwrap();
        match code {
            0=>break,
            3=>{
                let (a,b)=(grow(names.len()),grow(edges.len()));
                assert!(a>names.len() || b>edges.len());
                names.resize(a,0);
                edges.resize(b,0);
            }
            2=>panic!("no entry found for key"),
            _=>panic!("invalid K catalog"),
        }
    }
    let list=|s:u64|{
        let start=(s>>32) as usize;
        names[start..start+(s as u32 as usize)].iter().map(|word|{
            let at=(word>>32) as usize;
            String::from_utf8(text[at..at+(*word as u32 as usize)].to_vec()).unwrap()
        }).collect::<Vec<_>>()
    };
    let mut cursor=0;
    jobs.chunks_exact(9).enumerate().map(|(i,j)| {
        let reads=list(j[8]);
        let after=edges[cursor..cursor+reads.len()].iter().map(|&p|p as usize).collect();
        cursor+=reads.len();
        schedule::Job {
            #[cfg(test)]
            command:commands[i].command.clone(),
            seconds:f64::from_bits(j[0]),quiet:j[1]!=0,publishes:j[2]!=0,
            simulator_slots:j[3] as usize,
            pools:schedule::Pools{simulator:j[4] as usize,browser:j[5] as usize,early_target:j[6] as usize},
            exclusive:list(j[7]),reads,after,
        }
    }).collect()
}
