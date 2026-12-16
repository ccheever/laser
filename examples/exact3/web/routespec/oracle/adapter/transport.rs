use routespec_ffi as k;

fn output(mut call: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> Vec<u8> {
    let mut dst = vec![0; 1024];
    loop {
        match call(&mut dst).expect("K trap") {
            -1 => {
                let cap = dst.len().saturating_mul(2).min(u32::MAX as usize);
                assert!(cap > dst.len(), "K output exceeds the slice ABI");
                dst.resize(cap, 0)
            }
            -4 => panic!("DecodeError in shared href bytecode"),
            n if n >= 0 => {
                dst.truncate(n as usize);
                return dst;
            }
            code => panic!("invalid routespec input {code}"),
        }
    }
}

fn script(
    d: &[u8],
    mut emit: impl FnMut(&mut [u8], &mut [u8]) -> Result<i64, k::LaserError>,
) -> String {
    String::from_utf8(output(|dst| {
        emit(&mut vec![0; dst.len().max(d.len())], dst)
    }))
    .unwrap()
}

fn word(d: &[u8]) -> usize {
    u32::from_le_bytes(d[..4].try_into().unwrap()) as usize
}

fn rows(mut d: &[u8]) -> impl Iterator<Item = (usize, usize, usize, usize, &str, &str, &str)> {
    std::iter::from_fn(move || {
        if d.is_empty() {
            return None;
        }
        let [tag, x, y, z, na, nb, nc] = std::array::from_fn(|i| word(&d[4 * i..]));
        d = &d[28..];
        let mut next = |n| {
            let (s, rest) = d.split_at(n);
            d = rest;
            std::str::from_utf8(s).unwrap()
        };
        Some((tag, x, y, z, next(na), next(nb), next(nc)))
    })
}

fn spans(d: &[u8], mode: u32) -> Vec<std::ops::Range<usize>> {
    output(|dst| k::web_routespec_names(d, 4 + mode, dst))
        .chunks_exact(8)
        .map(|pair| word(pair)..word(pair) + word(&pair[4..]))
        .collect()
}
