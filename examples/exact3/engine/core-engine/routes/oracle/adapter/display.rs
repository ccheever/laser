fn route_render(code: u32, left: &str, right: &str) -> String {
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
        size = size.checked_mul(2).expect("spelling workspace");
    }
}
fn route_location(entry: &exact_route::Entry) -> String {
    route_render(0, &entry.url, &entry.fragment)
}
#[cfg(feature = "development")]
fn route_error(error: exact_location::Refusal) -> String {
    route_render(error.reason as u32 + 1, &error.detail, error.fix)
}
