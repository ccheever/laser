//! Host storage for bounded K text loans. The caller never re-scans
//! substituted text. A template is written by K with distinct field markers.
use crate::k;

pub const BLOCK: usize = 4096;

pub fn chunks(mut text: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let (piece, tail) = text.split_at(text.floor_char_boundary(BLOCK));
        text = tail;
        Some(piece)
    })
}

pub fn expand(dst: &mut Vec<u8>, pattern: &[u8], fields: &[(&str, u32)]) {
    let mut at = 0;
    while at < pattern.len() {
        let marker = k::gw_marker(pattern, at as u32).unwrap();
        let end = (marker >> 32) as usize;
        dst.extend_from_slice(&pattern[at..end]);
        let slot = marker as u32;
        if slot == 0 {
            break;
        }
        let (text, mode) = fields[slot as usize - 1];
        for chunk in chunks(text) {
            let mut loan = vec![0; chunk.len() * 6 + 2];
            let range = k::gw_piece(&mut loan, mode, chunk.as_bytes()).unwrap();
            assert_ne!(range, 0);
            dst.extend_from_slice(&loan[(range >> 32) as usize..range as u32 as usize]);
        }
        at = end + 1;
    }
}

pub fn header(bytes: &[u8], narrow: bool, parts: &mut [u64; 3]) -> u32 {
    let head = &bytes[..bytes.len().min(4)];
    let status = k::gw_header(bytes.len() as u64, head, &[], narrow, parts).unwrap();
    if status != 4 {
        return status;
    }
    let seed = &bytes[parts[0] as usize..parts[2] as usize];
    k::gw_header(bytes.len() as u64, head, seed, narrow, parts).unwrap()
}

pub fn actions(bytes: &[u8], block: usize) -> Option<Vec<(exact_game_core::Player, String)>> {
    let mut state = [0; 5];
    let mut rows = Vec::new();
    let mut triples = vec![0; bytes.len().min(block) + 6];
    while (state[4] as usize) < bytes.len() {
        let rest = &bytes[state[4] as usize..];
        let last = rest.len() <= block;
        let piece = &rest[..rest.len().min(block)];
        let before = state[4];
        let n = k::gw_lines(piece, last, &mut state, &mut triples).unwrap();
        if n == u32::MAX {
            return None;
        }
        assert!(state[4] > before);
        for row in triples[..n as usize].chunks_exact(3) {
            let text = &bytes[row[1] as usize..row[2] as usize];
            rows.push((
                exact_game_core::Player(row[0].try_into().unwrap()),
                String::from_utf8(text.to_vec()).unwrap(),
            ));
        }
    }
    Some(rows)
}

pub fn adopted(dst: &mut Vec<u8>, outcome: &str, tick: u64, hash: u64, reason: Option<&str>) {
    let mut pattern = [0; 192];
    let n = k::gw_adopted(&mut pattern, b"@", tick, hash, reason.is_some(), b"%").unwrap();
    dst.clear();
    expand(
        dst,
        &pattern[..n as usize],
        &[(outcome, 2), (reason.unwrap_or(""), 2)],
    );
}

pub fn holding(dst: &mut Vec<u8>, player: u8, name: &str) {
    let mut pattern = [0; 8];
    let n = k::gw_holding(&mut pattern, 0, player, b"@").unwrap();
    expand(dst, &pattern[..n as usize], &[(name, 0)]);
}

pub fn compare(a: &str, b: &str) -> i32 {
    let (mut left, mut right) = (a.as_bytes(), b.as_bytes());
    while !left.is_empty() || !right.is_empty() {
        let (x, xs) = left.split_at(BLOCK.min(left.len()));
        let (y, ys) = right.split_at(BLOCK.min(right.len()));
        let cmp = k::gw_compare(x, y).unwrap();
        if cmp != 0 {
            return cmp;
        }
        left = xs;
        right = ys;
    }
    0
}

pub fn insert<'a>(
    sorted: &mut Vec<u32>,
    key: &str,
    lookup: impl Fn(usize) -> &'a str,
) -> Option<usize> {
    let mut bounds = [0; 2];
    let mut cmp = 2;
    sorted.push(0);
    loop {
        let result = k::gw_seek(sorted, &mut bounds, cmp).unwrap();
        if result == 0 {
            return None;
        }
        let at = (result as u32 - 1) as usize;
        if result >> 32 == 0 {
            sorted.pop();
            return Some(at);
        }
        cmp = compare(lookup(at), key);
    }
}
