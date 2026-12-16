pub(super) fn simulate(
    jobs: &[Job], durations: &[f64], early: &[bool], work: &Work, mut record: impl FnMut(Run),
) -> Result<f64, String> {
    #[cfg(test)]
    let (workers, seed) = (work.replay_workers.unwrap_or(WORKERS), work.seed_replay_scans);
    #[cfg(not(test))]
    let (workers, seed) = (WORKERS, false);
    let rows = jobs.len();
    let p = Packet::pack(jobs, durations, early);
    let mut trace = vec![0; rows * 3];
    let mut result = [0; 4];
    let code = super::abi::lo_replay_simulate(
        &p.words, &p.names, p.text.as_bytes(), &p.offsets, &p.edges, &p.seconds, &p.early,
        index(workers), seed && cfg!(debug_assertions), cfg!(debug_assertions),
        &mut vec![0; rows], &mut vec![0; rows], &mut vec![0; rows],
        &mut vec![0; rows], &mut trace, &mut result,
    ).unwrap();
    let [used, limit, count, finish] = result;
    for run in trace.chunks_exact(3).take(count as usize) {
        record((run[0] as usize, f64::from_bits(run[1]), f64::from_bits(run[2])));
    }
    work.add(|c| c.replay_admission_visits += used);
    match code {
        0 => Ok(f64::from_bits(finish)),
        1|2 => Err(reason("",false,code,used,limit,0)),
        _ => panic!("invalid replay projection or overflow, status {code}"),
    }
}

pub(super) fn reason(section:&str,cold:bool,code:u32,value:u64,limit:u64,growth:u64)->String{
    let mut dst=vec![0;section.len()*2+320];
    let n=super::abi::lo_replay_report(section.as_bytes(),cold,code,value,limit,growth,&mut dst).unwrap();
    assert_ne!(n,0);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
