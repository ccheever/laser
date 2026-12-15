pub fn pairs(mut rest: &[u8]) -> impl Iterator<Item = (u8, String, String)> + '_ {
    fn width(s: &[u8]) -> usize {
        s.iter().rev().fold(0, |n, b| (n << 7) | *b as usize)
    }
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let (header, body) = rest.split_at(11);
        let (key, body) = body.split_at(width(&header[1..6]));
        let (raw, tail) = body.split_at(width(&header[6..]));
        rest = tail;
        Some((
            header[0],
            String::from_utf8(key.to_vec()).unwrap(),
            String::from_utf8(raw.to_vec()).unwrap(),
        ))
    })
}
