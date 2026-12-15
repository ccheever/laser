// The host lends the serial of the requested row. The same search serves
// both the typed look log and the publication log without copying either.
pub(crate) fn log_boundary(
    len: usize, bound: u64, expire: bool, at: impl Fn(usize) -> u64,
) -> usize {
    let mut p = crate::gc::gc_looks_log_probe(0, len as u64, bound, 0, false, expire).unwrap();
    loop {
        match p.action {
            0 => return usize::try_from(p.index).unwrap(),
            1 => {
                let serial = at(usize::try_from(p.index).unwrap());
                p = crate::gc::gc_looks_log_probe(
                    p.first, p.end, bound, serial, true, expire,
                ).unwrap();
            }
            2 => panic!("attempt to add with overflow"),
            _ => unreachable!(),
        }
    }
}

fn next_counter(value: u64) -> u64 {
    let next = crate::gc::gc_looks_advance(value).unwrap();
    if next.overflow { panic!("attempt to add with overflow"); }
    next.value
}

fn cursor_reset(serial: u64, emptied: u64, since: u64) -> bool {
    match crate::gc::gc_looks_cursor(serial, emptied, since).unwrap() {
        0 => false,
        1 => true,
        2 => panic!("attempt to add with overflow"),
        _ => unreachable!(),
    }
}
