fn reader<G: AsRef<str>>(grants: &[G], wanted: &str, oauth: &str) -> u32 {
    fn window(s: &str, pos: u64) -> &[u8] {
        let rest = &s.as_bytes()[pos as usize..];
        &rest[..rest.len().min(1 << 20)]
    }
    let mut job = ad_bindings::AdNames { row: 0, pos: 0, phase: 0 };
    let count = grants.len() as u64;
    let size = wanted.len() as u64;
    let mut action = ad_bindings::ad_grant(&mut job, count, size, 0, &[], &[]).unwrap();
    loop {
        let candidate = match action {
            1 => grants[job.row as usize].as_ref(),
            2 => oauth,
            3..=5 => return action - 3,
            _ => unreachable!(),
        };
        let pos = job.pos;
        action = ad_bindings::ad_grant(
            &mut job, count, size, candidate.len() as u64,
            window(wanted, pos), window(candidate, pos),
        ).unwrap();
    }
}
