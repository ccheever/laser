// Keep each FFI loan representable. K decides when to stop and which tag to issue.
fn compare(mut running: &[u8], mut again: &[u8]) -> u32 {
    let mut equal = true;
    loop {
        let tag = k::eod_compare_next(running.len() as u64, again.len() as u64, equal).unwrap();
        if tag != EOD_COMPARE {
            return tag;
        }
        let n = running.len().min(65536);
        let (a, rest_a) = running.split_at(n);
        let (b, rest_b) = again.split_at(n);
        equal = k::eod_compare(a, b).unwrap();
        running = rest_a;
        again = rest_b;
    }
}
