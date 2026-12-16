// Supply only the pair of windows named by K. Each name is a Rust str,
// so an intermediate byte window may split a valid UTF-8 code point.
pub fn paged<'a>(
    query: Option<&str>,
    rows: usize,
    name: impl Fn(usize) -> &'a str,
    page: usize,
) -> (bool, std::collections::BTreeSet<&'a str>) {
    let mut job = [0u64; 5];
    let mut result = std::collections::BTreeSet::new();
    let (mut a, mut b, mut more): (&[u8], &[u8], bool) = (&[], &[], false);
    loop {
        match super::at_seed_paged_names(query.is_some(), rows as u64, a, b, more, &mut job)
            .unwrap()
        {
            0 => return (false, result),
            1 => {
                let left = name(job[1] as usize);
                let right = query.unwrap_or_else(|| {
                    name((if job[0] == 1 { job[3] } else { job[2] }) as usize - 1)
                });
                let pos = job[4] as usize;
                a = &left.as_bytes()[pos..left.len().min(pos + page)];
                b = &right.as_bytes()[pos..right.len().min(pos + page)];
                more = left.len().max(right.len()) > pos + page;
            }
            2 => return (true, result),
            3 => {
                let next = name(job[3] as usize - 1);
                assert!(result.last().is_none_or(|&s| s < next));
                assert!(result.insert(next));
            }
            _ => unreachable!("invalid K name request"),
        }
    }
}
