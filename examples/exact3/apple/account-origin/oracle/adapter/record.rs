pub fn read_record(record: &str) -> Result<(AuthConfig, Vec<String>), String> {
    // A bad grant can appear verbatim in a refusal.
    if record.len() > u32::MAX as usize - 128 {
        return wide_read_record(record);
    }
    let s = record.as_bytes();
    let mut spans = vec![0; 16];
    let count = loop {
        let n = crate::k::ao_record(s, &mut spans).unwrap();
        if n != -10 {
            break n;
        }
        spans.resize(spans.len() * 2, 0);
    };
    let refusal = |code, bad: &[u8]| {
        let mut dst = vec![0; bad.len() + 128];
        let n = crate::k::ao_explain(code, bad, &mut dst).unwrap();
        assert_ne!(n, u32::MAX);
        dst.truncate(n as usize);
        String::from_utf8(dst).unwrap()
    };
    if count < 0 {
        return Err(refusal(count, &[]));
    }
    spans.truncate(count as usize);
    // Only URL operations need scratch. Client, secret, scope and
    // grant spans are borrowed from the original string.
    let url_bytes: usize = [0, 1, 2, 4]
        .into_iter()
        .map(|i| {
            let span = spans[i];
            (span >> 32) as usize - span as u32 as usize
        })
        .sum();
    if url_bytes > (u32::MAX as usize - 32) / 18 {
        return wide_read_record(record);
    }
    let room = 16 + 9 * url_bytes;
    let tag = crate::k::ao_validate(
        s,
        &spans,
        &mut [],
        &mut vec![0; room],
        &mut vec![0; room],
        &mut vec![0; 2 * room],
        &mut vec![0; 2 * room],
    )
    .unwrap();
    if tag != 0 {
        return Err(refusal(tag.into(), &[]));
    }
    let text = |x: u64| record[x as u32 as usize..(x >> 32) as usize].to_owned();
    let mut grants = vec![0; 8];
    let n = loop {
        let n = crate::k::ao_grants(s, spans[5], spans[6], &mut grants).unwrap();
        if n != -10 {
            break n;
        }
        grants.resize(grants.len() * 2, 0);
    };
    if n < 0 {
        return Err(refusal(n, text(grants[0]).as_bytes()));
    }
    grants.truncate(n as usize);
    let config = AuthConfig {
        issuer: text(spans[0]),
        authorization_endpoint: text(spans[1]),
        token_endpoint: text(spans[2]),
        client_id: text(spans[3]),
        callback_uri: text(spans[4]),
        access_secret: text(spans[5]),
        scopes: spans[7..].iter().copied().map(text).collect(),
    };
    Ok((config, grants.into_iter().map(text).collect()))
}

pub fn write_record(config: &AuthConfig, grants: &[String]) -> String {
    let mut data = Vec::new();
    let mut ends = Vec::new();
    for field in [
        &config.issuer,
        &config.authorization_endpoint,
        &config.token_endpoint,
        &config.client_id,
        &config.callback_uri,
        &config.access_secret,
    ]
    .into_iter()
    .chain(&config.scopes)
    .chain(grants)
    {
        if field.len() >= u32::MAX as usize - data.len() - ends.len() {
            return wide_write_record(config, grants);
        }
        data.extend_from_slice(field.as_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    let mut dst = vec![0; data.len() + ends.len()];
    let n = crate::k::ao_write(
        &data,
        &ends,
        config.scopes.len().try_into().unwrap(),
        &mut dst,
    )
    .unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}
