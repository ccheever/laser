fn project(
    units: &Units, commands: &[Command], recorded: &timings::Timings,
    rows: &[Option<&timings::Timing>], fallback: &[schedule::Job],
) -> (Vec<bool>, [Projection; 2]) {
    let mut jobs = jobs_with_timings(units, commands, recorded);
    let early = early_rows(units, commands, &mut jobs);
    let mut input = Vec::new();
    let mut packet=Packet::default();
    let mut exclusive=Vec::new();
    for (i, ((command, j), row)) in commands.iter().zip(&jobs).zip(rows).enumerate() {
        let unit = unit_for(units, command);
        let flags = super::layout::flags(unit, &command.command, &Job::default()).0;
        exclusive.push(packet.list(&j.exclusive));
        input.extend([
            flags as u64, early[i] as u64,
            j.seconds.to_bits(),
            row.map_or(0,|r| r.seconds.to_bits()),
            row.map_or(0,|r| r.build_seconds.to_bits()),
            row.map_or(2, |r| r.evidence as u64),
        ]);
    }
    let n = jobs.len();
    let mut data = vec![0; n*5+2];
    let mut seconds=vec![0;2*n+2];
    let mut priorities=vec![0;2*n];
    let mut writers=vec![0;n];
    let fallback:Vec<_>=fallback.iter().map(|j|j.seconds.to_bits()).collect();
    let count=super::abi::lo_replay_views(&mut input,&fallback,&exclusive,&packet.names,packet.text.as_bytes(),
        &mut data,&mut seconds,&mut priorities,&mut writers).unwrap();
    assert_ne!(count,u32::MAX);
    writers.truncate(count as usize);
    for (i,j) in jobs.iter_mut().enumerate() {
        if data[5*i]!=0 { j.reads.push("build-directory".into()); }
    }
    let shared = compilation_job(units,commands,&jobs,&early);
    jobs.push(schedule::Job {
        #[cfg(test)]
        command: "shared Cargo compilation".into(), ..shared
    });
    let view = |mut jobs:Vec<Job>, column:usize| {
        for (j,&bits) in jobs.iter_mut().zip(&priorities[n*column..n*(column+1)]) {
            j.seconds=f64::from_bits(bits);
        }
        let start=(n+1)*column;
        Projection {
            jobs,
            writers:writers.clone(),
            seconds:seconds[start..start+n].iter().copied().map(f64::from_bits).collect(),
            compile:f64::from_bits(seconds[start+n]),
        }
    };
    (early,[view(jobs.clone(),0),view(jobs,1)])
}

impl Projection {
    pub(super) fn from_record(
        units: &Units, commands: &[Command], recorded: &timings::Timings,
        rows: &[&timings::Timing],
    ) -> (Vec<bool>, [Self;2]) {
        let rows: Vec<_> = rows.iter().copied().map(Some).collect();
        project(units,commands,recorded,&rows,&[])
    }
    pub(super) fn durations(&self,cold:bool) -> Vec<f64> {
        let seconds:Vec<_>=self.seconds.iter().map(|s|s.to_bits()).collect();
        let mut dst=vec![0;seconds.len()+1];
        assert!(super::abi::lo_replay_durations(&seconds,self.compile.to_bits(),cold,&mut dst).unwrap());
        dst.into_iter().map(f64::from_bits).collect()
    }
