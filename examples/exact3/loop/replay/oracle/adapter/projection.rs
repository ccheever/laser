fn project(
    units: &Units, commands: &[Command], recorded: &timings::Timings,
    rows: &[Option<&timings::Timing>], fallback: &[schedule::Job],
) -> (Vec<bool>, [Projection; 2]) {
    let mut jobs = jobs_with_timings(units, commands, recorded);
    let early = early_rows(units, commands, &mut jobs);
    let mut input = Vec::new();
    for (i, ((command, j), row)) in commands.iter().zip(&jobs).zip(rows).enumerate() {
        let unit = unit_for(units, command);
        let flags = super::layout::flags(unit, &command.command, j).0;
        input.extend([
            flags as u64, early[i] as u64,
            fallback.get(i).unwrap_or(j).seconds.to_bits(),
            row.map_or(0,|r| r.seconds.to_bits()),
            row.map_or(0,|r| r.build_seconds.to_bits()),
            row.map_or(2, |r| r.evidence as u64),
        ]);
    }
    let n = jobs.len();
    let mut data = vec![0; n*5+2];
    assert_eq!(super::abi::lo_replay_project_rows(&input, &mut data).unwrap(),0);
    for (i,j) in jobs.iter_mut().enumerate() {
        if data[5*i]!=0 { j.reads.push("build-directory".into()); }
    }
    let shared = compilation_job(units,commands,&jobs,&early);
    jobs.push(schedule::Job {
        #[cfg(test)]
        command: "shared Cargo compilation".into(), ..shared
    });
    let mut measured = jobs.clone();
    for i in 0..n { measured[i].seconds=f64::from_bits(data[5*i+3]); }
    let view = |jobs, column| Projection {
        jobs,
        writers:(0..n).filter(|i|data[5*i+4]!=0).collect(),
        seconds:(0..n).map(|i|f64::from_bits(data[5*i+1+column])).collect(),
        compile:f64::from_bits(data[5*n+column]),
    };
    (early,[view(jobs,0usize),view(measured,1usize)])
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
