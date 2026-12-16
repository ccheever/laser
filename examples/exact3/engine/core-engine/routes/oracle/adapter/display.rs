fn route_render(code: u32, left: &str, right: &str) -> String {
    if left.len().saturating_add(right.len()) > 1 << 20 {
        return route_chunks(code, left, right, 1 << 20);
    }
    let mut dst = vec![0; left.len() + right.len() + 32];
    let mut size = 512 + dst.len() * 8;
    loop {
        let n = routes_k::route::ce_routes_render(
            code,
            left.as_bytes(),
            right.as_bytes(),
            &mut vec![0; size],
            &mut dst,
        )
        .unwrap();
        if n != 0 {
            dst.truncate((n - 1) as usize);
            return String::from_utf8(dst).unwrap();
        }
        size = route_grow(size).expect("spelling workspace");
    }
}
fn route_location(entry: &exact_route::Entry) -> String {
    route_render(0, &entry.url, &entry.fragment)
}
#[cfg(feature = "development")]
fn route_error(error: exact_location::Refusal) -> String {
    route_render(error.reason as u32 + 1, &error.detail, error.fix)
}

// Splits are byte offsets, including inside a UTF-8 scalar. Decode after
// joining all pieces. K supplies punctuation even for empty fields.
fn route_chunks(code: u32, left: &str, right: &str, width: usize) -> String {
    let mut out = Vec::new();
    for (second, field) in [(false, left), (true, right)] {
        let mut tail = field.as_bytes();
        let mut first = true;
        loop {
            let (piece, rest) = tail.split_at(width.min(tail.len()));
            let start = out.len();
            out.resize(start + piece.len() + 64, 0);
            let n = routes_k::route::ce_routes_piece(code, second, first, piece, &mut out[start..])
                .unwrap();
            assert_ne!(n, 0);
            out.truncate(start + n as usize - 1);
            if rest.is_empty() {
                break;
            }
            tail = rest;
            first = false;
        }
    }
    String::from_utf8(out).unwrap()
}
