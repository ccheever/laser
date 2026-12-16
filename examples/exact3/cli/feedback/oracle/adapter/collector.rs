fn collector_word(id: u32) -> String {
    let mut d = [0; 128];
    let n = k::xcli_collector_word(id, &mut d).unwrap();
    std::str::from_utf8(&d[..n.try_into().unwrap()])
        .unwrap()
        .to_owned()
}
fn collector_endpoint(explicit: Option<&str>) -> String {
    let fallback = if explicit.is_none() {
        env::var(collector_word(8)).unwrap_or_default()
    } else {
        String::new()
    };
    match k::xcli_endpoint_source(
        explicit.is_some(),
        explicit.unwrap_or_default().as_bytes(),
        fallback.as_bytes(),
    )
    .unwrap()
    {
        0 => explicit.unwrap().to_owned(),
        1 => fallback,
        2 => collector_word(0),
        _ => unreachable!(),
    }
}
fn ingest_token() -> Option<String> {
    env::var(collector_word(9))
        .ok()
        .filter(|s| k::xcli_identity_env(0, s.as_bytes()).unwrap() == 1)
}
fn validate_collector_endpoint(endpoint: &str) -> Result<(), String> {
    match k::xcli_endpoint(endpoint.as_bytes()).unwrap() {
        0 => Ok(()),
        n => Err(collector_word(n)),
    }
}
fn escape_curl_config_value(value: &str) -> Result<String, String> {
    let mut d = vec![0; 2 + 2 * value.len()];
    let n = k::xcli_header(value.as_bytes(), &mut d).unwrap();
    if n == -2 {
        return Err(collector_word(6));
    }
    d.truncate(n.try_into().unwrap());
    Ok(String::from_utf8(d).unwrap())
}
fn diary_url(endpoint: &str, id: Option<&str>) -> String {
    let mut d = vec![0; endpoint.len() + 16 + id.unwrap_or_default().len()];
    let n = k::xcli_diary_url(
        endpoint.as_bytes(),
        id.unwrap_or_default().as_bytes(),
        id.is_some(),
        &mut d,
    )
    .unwrap();
    d.truncate(n.try_into().unwrap());
    String::from_utf8(d).unwrap()
}
fn http_result(ok: bool, bytes: &[u8]) -> Result<(u16, String), String> {
    let mut d = vec![0; 3 * bytes.len()];
    let mut span = [0; 2];
    let n = k::xcli_http_result(ok, bytes, &mut d, &mut span).unwrap();
    let text = std::str::from_utf8(&d[span[0] as usize..(span[0] + span[1]) as usize])
        .unwrap()
        .to_owned();
    if n == -3 {
        Err(text)
    } else {
        Ok((n.try_into().unwrap(), text))
    }
}
fn confirmed(line: &str) -> bool {
    k::xcli_confirm(line.as_bytes()).unwrap()
}
