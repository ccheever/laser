pub(super) fn simulate(
    jobs: &[Job], durations: &[f64], early: &[bool], work: &Work, mut record: impl FnMut(Run),
) -> Result<f64, String> {
    let before = work.counts().replay_admission_visits;
    let mut runs = Vec::new();
    let result = original_simulate(jobs, durations, early, work, |run| {
        runs.extend([run.0 as u64, run.1.to_bits(), run.2.to_bits()]);
        record(run);
    });
    let visits = work.counts().replay_admission_visits - before;
    let p = Packet::pack(jobs, durations, early);
    super::lo_replay_capture(serde_json::json!(["simulate", p.words, p.names, p.text, p.offsets,
        p.edges, p.seconds, p.early, work.replay_workers.unwrap_or(WORKERS), work.seed_replay_scans,
        runs, visits, result.as_ref().map(|r| r.to_bits())]));
    result
}

#[test]
fn oracle_schedules() {
    let mut seed = 127_u64;
    let mut random = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    for n in 1..=24 {
        let mut jobs = Vec::new();
        let mut seconds = Vec::new();
        let mut early = Vec::new();
        for i in 0..n {
            let mut j = Job::default();
            j.quiet = random()%9 == 0;
            j.publishes = random()%4 == 0;
            j.seconds = (random()%7) as f64;
            if i>0 && random()%2 == 0 {
                j.after.push(random()%i);
            }
            if i%3 == 0 {
                j.exclusive.push(["browser","simulator","build-directory","checkout"][random()%4].into());
            } else if i%2 == 0 {
                j.reads.push("build-directory".into());
            }
            early.push(random()%2 == 0);
            jobs.push(j);
            seconds.push((random()%15) as f64 / 3.0);
        }
        if n == 4 { jobs[0].after.push(n); }
        let mut work = Work::default();
        work.replay_workers = Some(n%6);
        let _ = simulate(&jobs,&seconds,&early,&work,|_| {});
    }
}
