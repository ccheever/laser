pub fn read_record(record: &str) -> Result<(AuthConfig, Vec<String>), String> {
    let s = record.as_bytes();
    let mut spans = vec![0; s.len() + 7];
    let count = crate::k::ao_record(s, &mut spans).unwrap();
    const FIX: &str = "rebuild the app from its manifest";
    match count {
        -8 => {
            return Err(format!(
                "the sign-in record contains forbidden control bytes; {FIX}"
            ))
        }
        -7..=-1 => {
            return Err(format!(
                "the sign-in record has no `{}`; {FIX}",
                RECORD[(-1 - count) as usize]
            ))
        }
        _ => spans.truncate(usize::try_from(count).unwrap()),
    }
    let room = 16 + 9 * s.len();
    let tag = crate::k::ao_validate(
        s,
        &spans,
        &mut vec![0; s.len() * 5],
        &mut vec![0; room],
        &mut vec![0; room],
        &mut vec![0; 2 * room],
        &mut vec![0; 2 * room],
    )
    .unwrap();
    if tag != 0 {
        let mut buf = [0; 128];
        let n = crate::k::oa_help(tag, &mut buf).unwrap();
        return Err(format!(
            "invalid_config. {}",
            std::str::from_utf8(&buf[..n as usize]).unwrap()
        ));
    }
    let text = |x: u64| record[x as u32 as usize..(x >> 32) as usize].to_owned();
    let mut grants = vec![0; s.len() + 1];
    let n = crate::k::ao_grants(s, spans[5], spans[6], &mut grants).unwrap();
    match n {
        -11 => {
            return Err(format!(
                "the sign-in record contains an empty grant line; {FIX}"
            ))
        }
        -12 => {
            return Err(format!(
                "the sign-in record contains invalid grant `{}`; {FIX}",
                text(grants[0])
            ))
        }
        _ => grants.truncate(usize::try_from(n).unwrap()),
    }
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
