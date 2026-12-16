use ss_bindings::ffi as host_ffi;
fn parse_query(target: &str) -> (&str, BTreeMap<String, String>) {
    let mut temp = vec![0; target.len()];
    let mut data = vec![0; ss_bindings::extent(target.len() * 3)];
    let mut pairs = vec![0; ss_bindings::extent(target.len() * 2)];
    let r = host_ffi::ss_parse_query(target.as_bytes(), &mut temp, &mut data, &mut pairs).unwrap();
    assert_ne!(r, u64::MAX);
    let string = |x: u64| {
        let i = x as u32 as usize;
        std::str::from_utf8(&data[i..i + (x >> 32) as usize])
            .unwrap()
            .to_owned()
    };
    (
        &target[..r as u32 as usize],
        pairs[..(r >> 32) as usize]
            .chunks_exact(2)
            .map(|p| (string(p[0]), string(p[1])))
            .collect(),
    )
}
fn request_host_name(headers: &BTreeMap<String, String>, fallback: &str) -> String {
    let host = headers.get("host");
    let data = host.map(String::as_str).unwrap_or("");
    match host_ffi::ss_request_host_name(data.as_bytes(), host.is_some()).unwrap() {
        u32::MAX => fallback.into(),
        n => data[..n as usize].into(),
    }
}
