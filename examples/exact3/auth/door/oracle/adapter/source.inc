fn source_row<'a>(
    count: usize,
    name_at: impl Fn(usize) -> &'a str,
    source: &str,
) -> Result<usize, String> {
    fn window(text: &str, pos: u64) -> &[u8] {
        let rest = &text.as_bytes()[pos as usize..];
        &rest[..rest.len().min(1 << 20)]
    }
    let mut job = ad_bindings::AdNames::default();
    let mut reason = [0; 32];
    let size = source.len() as u64;
    let mut action = ad_bindings::ad_find_source(
        &mut job, count as u64, size, 0, &[], &[], &mut reason,
    ).unwrap();
    loop {
        match action {
            1 => {
                let peer = name_at(job.row as usize);
                let pos = job.pos;
                action = ad_bindings::ad_find_source(
                    &mut job, count as u64, size, peer.len() as u64,
                    window(source, pos), window(peer, pos), &mut reason,
                ).unwrap();
            }
            2 => return Ok(job.row as usize),
            3 => {
                let at = job.pos as usize;
                let mut text = String::from_utf8(reason[..at].to_vec()).unwrap();
                text.push_str(source);
                text.push_str(std::str::from_utf8(&reason[at..at + 1]).unwrap());
                return Err(text);
            }
            _ => unreachable!("invalid source loan"),
        }
    }
}
