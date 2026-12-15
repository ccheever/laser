use ss_bindings::routes::ffi as route;
fn write_http_chunk(stream: &mut TcpStream, data: &[u8]) -> std::io::Result<()> {
    let mut chunk = vec![0; data.len() + 12];
    let r = route::ss_http_chunk(data, &mut chunk).unwrap();
    assert_eq!(r as u32, 0);
    if r == 0 {
        return Ok(());
    }
    stream.write_all(&chunk[..(r >> 32) as usize])?;
    stream.flush()
}
fn negotiation(
    query: &BTreeMap<String, String>,
    headers: &BTreeMap<String, String>,
) -> (&'static str, bool, Option<u64>, Option<u64>, Option<u64>) {
    let mut v = [0; 3];
    let header = |k: &str| headers.get(k).map(String::as_bytes).unwrap_or_default();
    let flags = route::ss_negotiate(
        query
            .get("section")
            .map(String::as_bytes)
            .unwrap_or_default(),
        header("accept"),
        header("x-exact-push-epoch"),
        header("x-exact-skeleton-id"),
        header("x-exact-last-seq"),
        &mut v,
    )
    .unwrap();
    (
        ["overview", "finance", "study"][(flags & 3) as usize],
        flags & 4 != 0,
        (flags & 8 != 0).then_some(v[0]),
        (flags & 16 != 0).then_some(v[1]),
        (flags & 64 != 0).then_some(v[2]),
    )
}
