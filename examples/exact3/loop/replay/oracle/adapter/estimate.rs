pub(super) fn estimate(
    units: &Units, commands: &[Command], recorded: &timings::Timings, jobs: &[schedule::Job],
) -> Result<f64, String> {
    let rows:Vec<_>=commands.iter().map(|c|
        recorded.get(timings::identity(c.command.as_str(),unit_for(units,c)))
    ).collect();
    let (early,[full,_])=project(units,commands,recorded,&rows,jobs);
    simulate(&full.jobs,&full.durations(true),&early,&Work::default(),|_|{})
}
