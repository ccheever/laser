// The caller lends one scalar-aligned window at a time, retaining the
// original String as the backing store for the eventual result.
pub fn grow(len: usize) -> usize {
    let next = len.saturating_mul(2).min(u32::MAX as usize);
    assert!(next > len, "one output exhausted the ABI slice");
    next
}

pub const PART: usize = 64 * 1024;
pub fn lend(s: &str) -> std::io::Result<()> {
    let mut at = 0;
    while at < s.len() {
        let end = s.floor_char_boundary((at + PART).min(s.len()));
        let next = ffi::cli_fe_part(at as u64, s.len() as u64, &s.as_bytes()[at..end]).unwrap();
        if next != end as i64 {
            return Err(std::io::Error::other("source part rejected"));
        }
        at = next as usize;
    }
    Ok(())
}

// K selects the keys, byte windows, output permutation and pass boundaries.
// Byte comparisons may split UTF-8. Only input validation needs whole scalars.
pub fn ordered<T>(rows: Vec<T>, descending: bool, key: fn(&T) -> (&[u8], &[u8])) -> Vec<T> {
    let mut ids: Vec<usize> = (0..rows.len()).collect();
    let mut dst = Vec::with_capacity(rows.len());
    let mut q = [0u64; 6];
    loop {
        let window = |index: u64| {
            let Some(&id) = ids.get(index as usize) else {
                return (&[][..], true);
            };
            let (a, b) = key(&rows[id]);
            let field = if q[4] == 0 { a } else { b };
            let rest = &field[q[5] as usize..];
            (&rest[..rest.len().min(PART)], rest.len() <= PART)
        };
        let [x, y] = [q[2], q[3]];
        let (a, ea) = window(x);
        let (b, eb) = window(y);
        match ffi::cli_fe_order(rows.len() as u64, descending, a, b, ea, eb, &mut q).unwrap() {
            0 => break,
            1 => dst.push(ids[x as usize]),
            2 => dst.push(ids[y as usize]),
            3 => (),
            4 => {
                assert_eq!(dst.len(), rows.len());
                std::mem::swap(&mut dst, &mut ids);
                dst.clear();
            }
            op => panic!("invalid order request {op}"),
        }
    }
    let mut rows: Vec<_> = rows.into_iter().map(Some).collect();
    ids.into_iter().map(|i| rows[i].take().unwrap()).collect()
}

pub fn ordered_sources(rows: Vec<(String, String)>) -> Vec<(String, String)> {
    ordered(rows, false, |(name, text)| {
        (name.as_bytes(), text.as_bytes())
    })
}
